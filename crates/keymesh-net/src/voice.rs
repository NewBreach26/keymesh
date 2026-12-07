use serde::{Deserialize, Serialize};

use crate::{NetError, NetResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActiveCallViewMode {
    FullPanel,
    MinimizedTopPill,
    FloatingMiniWindow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallPhase {
    Idle,
    Outgoing { peer_id: String, peer_name: String, avatar_char: char },
    Incoming { peer_id: String, peer_name: String, avatar_char: char, ring_muted: bool },
    Active {
        peer_id: String,
        peer_name: String,
        avatar_char: char,
        elapsed_secs: u32,
        muted: bool,
        speaker_on: bool,
        latency_ms: u32,
        view_mode: ActiveCallViewMode,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioDeviceList {
    pub microphones: Vec<String>,
    pub speakers: Vec<String>,
    pub selected_mic: usize,
    pub selected_speaker: usize,
}

impl Default for AudioDeviceList {
    fn default() -> Self {
        Self {
            microphones: vec!["默认麦克风 (Realtek Audio)".into(), "耳机麦克风 (USB)".into()],
            speakers: vec!["默认扬声器 (Realtek Audio)".into(), "耳机 (USB)".into()],
            selected_mic: 0,
            selected_speaker: 0,
        }
    }
}

/// "00:08:24" (HH:MM:SS) timer shown in the active call panel.
pub fn format_call_timer(secs: u32) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
}

/// "05:12" (MM:SS), or "HH:MM:SS" when an hour or longer.
pub fn format_call_duration(secs: u32) -> String {
    if secs >= 3600 {
        format_call_timer(secs)
    } else {
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceEngine {
    pub phase: CallPhase,
    pub audio_devices: AudioDeviceList,
    elapsed_f: f64,
    tick_count: u64,
}

impl Default for VoiceEngine {
    fn default() -> Self {
        Self { phase: CallPhase::Idle, audio_devices: AudioDeviceList::default(), elapsed_f: 0.0, tick_count: 0 }
    }
}

impl VoiceEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_idle(&self) -> bool {
        self.phase == CallPhase::Idle
    }

    pub fn start_outgoing(&mut self, peer_id: &str, peer_name: &str, avatar_char: char) -> NetResult<()> {
        if !self.is_idle() {
            return Err(NetError::InvalidState);
        }
        self.phase = CallPhase::Outgoing {
            peer_id: peer_id.into(),
            peer_name: peer_name.into(),
            avatar_char,
        };
        Ok(())
    }

    /// Simulate an incoming call from the default demo caller 王芳 / '王'.
    pub fn simulate_incoming(&mut self) -> NetResult<()> {
        self.simulate_incoming_from("friend-wang", "王芳", '王')
    }

    pub fn simulate_incoming_from(&mut self, peer_id: &str, peer_name: &str, avatar_char: char) -> NetResult<()> {
        if !self.is_idle() {
            return Err(NetError::InvalidState);
        }
        self.phase = CallPhase::Incoming {
            peer_id: peer_id.into(),
            peer_name: peer_name.into(),
            avatar_char,
            ring_muted: false,
        };
        Ok(())
    }

    /// Accept an incoming call, or (simulated) the remote answering our outgoing call.
    pub fn accept(&mut self) -> NetResult<()> {
        let (peer_id, peer_name, avatar_char) = match &self.phase {
            CallPhase::Incoming { peer_id, peer_name, avatar_char, .. }
            | CallPhase::Outgoing { peer_id, peer_name, avatar_char } => {
                (peer_id.clone(), peer_name.clone(), *avatar_char)
            }
            _ => return Err(NetError::InvalidState),
        };
        self.elapsed_f = 0.0;
        self.tick_count = 0;
        self.phase = CallPhase::Active {
            peer_id,
            peer_name,
            avatar_char,
            elapsed_secs: 0,
            muted: false,
            speaker_on: true,
            latency_ms: 24,
            view_mode: ActiveCallViewMode::FullPanel,
        };
        Ok(())
    }

    /// Reject an incoming call (or cancel an outgoing one). Returns to Idle.
    pub fn reject(&mut self) -> NetResult<()> {
        match self.phase {
            CallPhase::Incoming { .. } | CallPhase::Outgoing { .. } => {
                self.phase = CallPhase::Idle;
                Ok(())
            }
            _ => Err(NetError::InvalidState),
        }
    }

    pub fn mute_ring(&mut self) -> NetResult<()> {
        match &mut self.phase {
            CallPhase::Incoming { ring_muted, .. } => {
                *ring_muted = true;
                Ok(())
            }
            _ => Err(NetError::InvalidState),
        }
    }

    /// Returns the new `muted` value.
    pub fn toggle_mute(&mut self) -> NetResult<bool> {
        match &mut self.phase {
            CallPhase::Active { muted, .. } => {
                *muted = !*muted;
                Ok(*muted)
            }
            _ => Err(NetError::InvalidState),
        }
    }

    /// Returns the new `speaker_on` value.
    pub fn toggle_speaker(&mut self) -> NetResult<bool> {
        match &mut self.phase {
            CallPhase::Active { speaker_on, .. } => {
                *speaker_on = !*speaker_on;
                Ok(*speaker_on)
            }
            _ => Err(NetError::InvalidState),
        }
    }

    pub fn set_view_mode(&mut self, mode: ActiveCallViewMode) -> NetResult<()> {
        match &mut self.phase {
            CallPhase::Active { view_mode, .. } => {
                *view_mode = mode;
                Ok(())
            }
            _ => Err(NetError::InvalidState),
        }
    }

    /// Advance the call timer (Active only) and jitter the latency readout.
    pub fn tick(&mut self, dt_secs: f64) {
        if let CallPhase::Active { elapsed_secs, latency_ms, .. } = &mut self.phase {
            self.elapsed_f += dt_secs.max(0.0);
            self.tick_count += 1;
            *elapsed_secs = self.elapsed_f as u32;
            *latency_ms = 20 + ((self.tick_count * 3) % 11) as u32;
        }
    }

    pub fn active_peer_id(&self) -> Option<&str> {
        match &self.phase {
            CallPhase::Outgoing { peer_id, .. }
            | CallPhase::Incoming { peer_id, .. }
            | CallPhase::Active { peer_id, .. } => Some(peer_id.as_str()),
            CallPhase::Idle => None,
        }
    }

    /// Timer text "00:08:24" for the active call, if any.
    pub fn timer_label(&self) -> Option<String> {
        match &self.phase {
            CallPhase::Active { elapsed_secs, .. } => Some(format_call_timer(*elapsed_secs)),
            _ => None,
        }
    }

    /// End the call. Active calls return `Some("语音通话 · 时长 05:12")` for the chat call log;
    /// ringing calls just cancel and return `None`.
    pub fn hang_up(&mut self) -> Option<String> {
        let summary = match &self.phase {
            CallPhase::Active { elapsed_secs, .. } => {
                Some(format!("语音通话 · 时长 {}", format_call_duration(*elapsed_secs)))
            }
            _ => None,
        };
        self.phase = CallPhase::Idle;
        self.elapsed_f = 0.0;
        self.tick_count = 0;
        summary
    }

    pub fn select_microphone(&mut self, index: usize) -> NetResult<()> {
        if index >= self.audio_devices.microphones.len() {
            return Err(NetError::InvalidState);
        }
        self.audio_devices.selected_mic = index;
        Ok(())
    }

    pub fn select_speaker(&mut self, index: usize) -> NetResult<()> {
        if index >= self.audio_devices.speakers.len() {
            return Err(NetError::InvalidState);
        }
        self.audio_devices.selected_speaker = index;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_formats() {
        assert_eq!(format_call_timer(504), "00:08:24");
        assert_eq!(format_call_duration(312), "05:12");
    }

    #[test]
    fn voice_state_machine() {
        let mut v = VoiceEngine::new();
        assert!(v.toggle_mute().is_err());
        v.simulate_incoming().unwrap();
        assert!(v.start_outgoing("x", "y", 'y').is_err());
        v.mute_ring().unwrap();
        match &v.phase {
            CallPhase::Incoming { peer_name, avatar_char, ring_muted, .. } => {
                assert_eq!(peer_name, "王芳");
                assert_eq!(*avatar_char, '王');
                assert!(*ring_muted);
            }
            p => panic!("{p:?}"),
        }
        v.accept().unwrap();
        assert!(v.toggle_mute().unwrap());
        assert!(!v.toggle_speaker().unwrap());
        v.set_view_mode(ActiveCallViewMode::MinimizedTopPill).unwrap();
        v.tick(312.4);
        assert_eq!(v.timer_label().unwrap(), "00:05:12");
        assert_eq!(v.hang_up().unwrap(), "语音通话 · 时长 05:12");
        assert!(v.is_idle());

        v.start_outgoing("friend-chen", "陈明 (运维)", '陈').unwrap();
        v.reject().unwrap();
        assert!(v.is_idle());
        v.simulate_incoming().unwrap();
        v.reject().unwrap();
        assert_eq!(v.hang_up(), None);
    }
}
