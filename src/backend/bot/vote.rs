use std::collections::BTreeSet;

use whatsapp_rust::prelude::*;
use whatsapp_rust::PollVoteCiphertext;

use super::identity::canon;
use super::publish;
use crate::backend::event::Event;
use crate::backend::kind::Kind;
use crate::backend::model::{Row, State, ME};
use crate::backend::poll::Poll;
use crate::storage::messages;

pub fn cast(m: &wa::Message, chat: &str, voter: &str, ts: u64) -> Option<Event> {
    let update = m.get_base_message().poll_update_message.as_option()?;
    let sealed = update.vote.as_option()?;
    Some(Event::Vote {
        chat: chat.into(),
        poll: update.poll_creation_message_key.as_option()?.id.clone()?,
        voter: voter.into(),
        ts,
        payload: sealed.enc_payload.as_deref().unwrap_or_default().to_vec(),
        iv: sealed.enc_iv.as_deref().unwrap_or_default().to_vec(),
    })
}

pub async fn apply(client: &Client, event: Event) {
    let mut events = [event];
    messages::save(&mut events);
    tallies(client, &events).await;
}

pub async fn tallies(client: &Client, events: &[Event]) {
    let touched: BTreeSet<(&str, &str)> = events
        .iter()
        .filter_map(|e| match e {
            Event::Vote { chat, poll, .. } => Some((chat.as_str(), poll.as_str())),
            Event::Message { chat, row, .. } if row.poll.is_some() => Some((chat.as_str(), row.id.as_str())),
            _ => None,
        })
        .collect();
    for (chat, id) in touched {
        tally(client, chat, id).await;
    }
}

async fn tally(client: &Client, chat: &str, id: &str) {
    let Some(poll) = messages::poll(chat, id) else { return };
    let Ok(creator) = poll.creator.parse::<Jid>() else { return };
    let ballots = messages::ballots(chat, id);
    let voters: Vec<Option<Jid>> = ballots.iter().map(|b| b.0.parse().ok()).collect();
    let sealed: Vec<(&Jid, PollVoteCiphertext)> = ballots.iter().zip(&voters).filter_map(|(b, v)| Some((v.as_ref()?, PollVoteCiphertext { enc_payload: &b.1, enc_iv: &b.2 }))).collect();
    let Ok(found) = client.polls().aggregate_votes(&poll.options, &sealed, &poll.secret, id, &creator).await else { return };
    let me = client.pn().map(|j| j.to_non_ad().to_string());
    let mut votes: Vec<Vec<String>> = Vec::new();
    for option in found {
        let mut who = Vec::new();
        for voter in option.voters {
            let jid = canon(client, &voter).await;
            who.push(if me.as_deref() == Some(jid.as_str()) { ME.into() } else { jid });
        }
        votes.push(who);
    }
    if !votes.iter().flatten().any(|v| v == ME) {
        for (_, who) in votes.iter_mut().enumerate().filter(|(i, _)| poll.mine(*i)) {
            who.push(ME.into());
        }
    }
    publish(Event::Votes { chat: chat.into(), id: id.into(), votes });
}

pub async fn create(client: &Client, chat: String, name: String, options: Vec<String>, most: u32) {
    let Ok(to) = chat.parse::<Jid>() else { return };
    let made = match client.polls().create(to, &name, &options, most).await {
        Ok(made) => made,
        Err(e) => return log::error!("poll to {chat} failed: {e}"),
    };
    let poll = Poll { options, secret: made.secret().as_bytes().to_vec(), creator: made.creator().to_non_ad().to_string(), most, ..Poll::default() };
    let row = Row { kind: Kind::Poll, poll: Some(poll), state: State::Sent, ..Row::sending(made.send_result().message_id.to_string(), name) };
    publish(Event::Message { chat, name: String::new(), row });
}

pub async fn send(client: &Client, chat: String, id: String, picked: Vec<String>) {
    let Some(poll) = messages::poll(&chat, &id) else { return };
    let (Ok(to), Ok(creator)) = (chat.parse::<Jid>(), poll.creator.parse::<Jid>()) else { return };
    if client.polls().vote_raw(to, &id, &creator, &poll.secret, &picked).await.is_err() {
        return;
    }
    let votes = poll.options.iter().enumerate().map(|(i, name)| {
        let mut who: Vec<String> = poll.votes.get(i).into_iter().flatten().filter(|v| *v != ME).map(String::from).collect();
        if picked.contains(name) {
            who.push(ME.into());
        }
        who
    });
    publish(Event::Votes { chat, id, votes: votes.collect() });
}
