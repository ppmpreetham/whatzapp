mod audio;
mod video;

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::Notify;
use whatsapp_rust::prelude::*;
use whatsapp_rust::types::call::{CallAction, IncomingCall};
use whatsapp_rust::types::events::Event as Wa;
use whatsapp_rust::voip::{CallEvent, CallHandle, VideoState, VideoUpgradeToken};

use super::identity::canon;
use crate::backend::call::{Act, Call, Filter, Phase, Side, Video, NOISE, SCREEN};
use crate::backend::event::{emit, Event};

#[derive(Clone)]
enum Line {
    Ringing(Box<IncomingCall>),
    Live(CallHandle),
}

static LINE: Mutex<Option<Line>> = Mutex::new(None);
static REFRESH: Notify = Notify::const_new();
static ASKED: Mutex<Option<VideoUpgradeToken>> = Mutex::new(None);

fn line() -> MutexGuard<'static, Option<Line>> {
    LINE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn show(call: Call) {
    emit(Event::Call(Some(call)));
}

fn asked() -> MutexGuard<'static, Option<VideoUpgradeToken>> {
    ASKED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn states(handle: &CallHandle) -> (VideoState, VideoState) {
    handle.video_states().unwrap_or((VideoState::Disabled, VideoState::Disabled))
}

fn video_of(handle: &CallHandle) -> Video {
    match states(handle) {
        (_, theirs) if theirs.is_upgrade_request() => Video::Asked,
        (VideoState::Enabled, _) => Video::On,
        _ => Video::Off,
    }
}

fn clear() {
    *line() = None;
    emit(Event::Call(None));
}

pub async fn event(event: &Wa, client: &Client) {
    match event {
        Wa::IncomingCall(call) => ring(call, client).await,
        Wa::MissedCall(_) | Wa::CallEndedElsewhere(_) => dismiss(),
        _ => {}
    }
}

async fn ring(call: &IncomingCall, client: &Client) {
    match call.action {
        CallAction::Offer { group_jid: None, .. } if line().is_none() => {
            *line() = Some(Line::Ringing(Box::new(call.clone())));
            show(Call::new(&canon(client, &call.from.to_string()).await, Phase::Incoming));
        }
        CallAction::Terminate { .. } | CallAction::Reject { .. } => dismiss(),
        _ => {}
    }
}

fn dismiss() {
    if matches!(*line(), Some(Line::Ringing(_))) {
        clear();
    }
}

pub async fn act(client: &Client, act: Act) {
    match act {
        Act::Dial { peer, video } => dial(client, peer, video).await,
        Act::Answer => answer(client).await,
        Act::Hangup => hangup(client).await,
        Act::Mute => mute().await,
        Act::Video => video().await,
        Act::Filter => Filter::cycle(),
        Act::Noise => NOISE.flip(),
        Act::Screen => SCREEN.flip(),
    }
    REFRESH.notify_one();
}

async fn dial(client: &Client, peer: String, video: bool) {
    let Ok(jid) = peer.parse::<Jid>() else { return };
    show(Call::new(&peer, Phase::Calling));
    let (mic, speaker) = audio::open();
    let voip = client.voip();
    let mut call = voip.call(&jid).audio(mic, speaker);
    if video {
        let (source, sink) = video::open();
        call = call.video(source, sink);
    }
    match call.start().await {
        Ok(handle) => hold(handle, peer),
        Err(e) => {
            log::error!("call {peer} failed: {e}");
            clear();
        }
    }
}

async fn answer(client: &Client) {
    let Some(Line::Ringing(call)) = line().take() else { return };
    let peer = canon(client, &call.from.to_string()).await;
    let (mic, speaker) = audio::open();
    let voip = client.voip();
    let mut accept = voip.accept(&call).audio(mic, speaker);
    if matches!(call.action, CallAction::Offer { is_video: true, .. }) {
        let (source, sink) = video::open();
        accept = accept.video(source, sink);
    }
    match accept.start().await {
        Ok(handle) => {
            show(Call::new(&peer, Phase::Active(0)));
            hold(handle, peer);
        }
        Err(e) => {
            log::error!("answer {peer} failed: {e}");
            clear();
        }
    }
}

async fn hangup(client: &Client) {
    let held = line().take();
    match held {
        Some(Line::Live(handle)) => {
            handle.terminate().await;
        }
        Some(Line::Ringing(call)) => {
            client.voip().reject(&call).await.inspect_err(|e| log::warn!("reject failed: {e}")).ok();
            clear();
        }
        None => {}
    }
}

async fn mute() {
    let Some(Line::Live(handle)) = line().clone() else { return };
    handle.set_muted(!handle.is_muted()).await.inspect_err(|e| log::warn!("mute failed: {e}")).ok();
}

async fn video() {
    let Some(Line::Live(handle)) = line().clone() else { return };
    let token = asked().take();
    let result = if video_of(&handle) == Video::On {
        handle.stop_video().await
    } else {
        let (source, sink) = video::open();
        match (token, states(&handle).0) {
            (Some(token), _) => handle.accept_video(token, source, sink).await,
            (None, VideoState::Stopped) => handle.resume_video(source, sink).await,
            (None, _) => handle.start_video(source, sink).await,
        }
    };
    if let Err(e) = result {
        log::error!("video failed: {e}");
    }
}

fn hold(handle: CallHandle, peer: String) {
    *line() = Some(Line::Live(handle.clone()));
    tokio::spawn(async move {
        let Some(mut events) = handle.take_events() else { return };
        let (mut ticker, mut since) = (tokio::time::interval(Duration::from_secs(1)), None::<Instant>);
        loop {
            tokio::select! {
                () = handle.wait_ended() => break,
                Ok(event) = events.recv() => match event {
                    CallEvent::VideoKeyframeNeeded => video::keyframe(),
                    CallEvent::PeerVideoStateChanged { state, upgrade_token, .. } if state.is_upgrade_request() => *asked() = upgrade_token,
                    _ => {}
                },
                _ = ticker.tick() => {}
                () = REFRESH.notified() => {}
            }
            if handle.media_connected() {
                since.get_or_insert_with(Instant::now);
            }
            if states(&handle).1 != VideoState::Enabled {
                Side::Peer.post(None);
            }
            let phase = since.map_or(Phase::Calling, |start| Phase::Active(start.elapsed().as_secs()));
            show(Call { muted: handle.is_muted(), video: video_of(&handle), ..Call::new(&peer, phase) });
        }
        clear();
    });
}
