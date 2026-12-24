//! Sound for both platforms behind one API: effects, looped ambience and modal music.
//!
//! Every sound is an Ogg Vorbis file in `assets/audio/`, read through `files::read` and decoded here with symphonia
//! to 16-bit samples at 32 kHz. Desktop plays the samples through a rodio mixer. The browser plays the same samples
//! through WebAudio. Both share one layer that keeps the state: what ambience and music should be playing, the
//! volumes, and the one-shot voices.
//!
//! Without an audio device every call is accepted and nothing is heard, so the game never fails for want of sound.
//! In the browser nothing is created until the first pointer press, touch or key, which browsers require before
//! they allow audio. Until then every call is remembered and applied when audio starts.
//!
//! Gains are smoothed in the audio thread, so changing them never clicks. Loops crossfade over about two seconds.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

/// Sample rate of every shipped file. Set by tools/audio.
pub const RATE: u32 = 32_000;

/// One-shot voices allowed at once. The oldest is faded out when a new one starts.
const ONE_SHOT_LIMIT: usize = 24;
/// Crossfade time for ambience and for a music change, in seconds.
const CROSSFADE: f32 = 2.0;
/// Fade time for a volume slider, in seconds.
const VOLUME_FADE: f32 = 0.1;
/// Fade time for a one-shot's start, in seconds. Short enough to be instant, long enough not to click.
const ONE_SHOT_FADE: f32 = 0.004;

type VoiceId = u64;

/// A surface a footstep lands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Surface {
    Stone,
    Cobble,
    Timber,
    Earth,
}

/// A short sound effect. Each variant has its own file, listed by `Sound::file`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// The cathedral bell, strike note D4.
    CathedralBell,
    /// A footfall on a surface. The variant is taken modulo four.
    Footstep(Surface, u8),
    /// Cloth moving. The variant is taken modulo two.
    Cloth(u8),
    /// A letter lifted from a table.
    LetterTake,
    /// Sealing wax cracking.
    SealBreak,
    /// A page turned.
    PageTurn,
    /// A light tap on a control.
    UiTap,
    /// A panel opening.
    UiOpen,
    /// A panel closing.
    UiClose,
    /// A control that cannot be used right now.
    UiRefusal,
    /// Coins set down or counted.
    UiCoin,
    /// A vote-cast stamp pressed onto paper.
    VoteStamp,
    /// The herald's horn.
    HeraldHorn,
}

impl Sound {
    /// The asset name, without folder or extension.
    pub fn file(self) -> &'static str {
        const STEPS: [[&str; 4]; 4] = [
            ["step_stone_1", "step_stone_2", "step_stone_3", "step_stone_4"],
            ["step_cobble_1", "step_cobble_2", "step_cobble_3", "step_cobble_4"],
            ["step_timber_1", "step_timber_2", "step_timber_3", "step_timber_4"],
            ["step_earth_1", "step_earth_2", "step_earth_3", "step_earth_4"],
        ];
        const CLOTH: [&str; 2] = ["cloth_1", "cloth_2"];
        match self {
            Sound::CathedralBell => "bell_cathedral",
            Sound::Footstep(surface, variant) => STEPS[surface as usize][(variant % 4) as usize],
            Sound::Cloth(variant) => CLOTH[(variant % 2) as usize],
            Sound::LetterTake => "letter_take",
            Sound::SealBreak => "seal_break",
            Sound::PageTurn => "page_turn",
            Sound::UiTap => "ui_tap",
            Sound::UiOpen => "ui_open",
            Sound::UiClose => "ui_close",
            Sound::UiRefusal => "ui_refusal",
            Sound::UiCoin => "ui_coin",
            Sound::VoteStamp => "vote_stamp",
            Sound::HeraldHorn => "horn_herald",
        }
    }

    /// Every sound, with each footstep and cloth variant.
    pub fn all() -> Vec<Sound> {
        let mut all = vec![
            Sound::CathedralBell,
            Sound::LetterTake,
            Sound::SealBreak,
            Sound::PageTurn,
            Sound::UiTap,
            Sound::UiOpen,
            Sound::UiClose,
            Sound::UiRefusal,
            Sound::UiCoin,
            Sound::VoteStamp,
            Sound::HeraldHorn,
        ];
        for surface in [Surface::Stone, Surface::Cobble, Surface::Timber, Surface::Earth] {
            for variant in 0..4 {
                all.push(Sound::Footstep(surface, variant));
            }
        }
        all.push(Sound::Cloth(0));
        all.push(Sound::Cloth(1));
        all
    }
}

/// A looped background sound. Several can play at once, each with a weight from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ambience {
    River,
    Wind,
    Birds,
    /// A wordless market murmur.
    Market,
}

impl Ambience {
    pub const ALL: [Ambience; 4] = [Ambience::River, Ambience::Wind, Ambience::Birds, Ambience::Market];

    pub fn file(self) -> &'static str {
        match self {
            Ambience::River => "amb_river",
            Ambience::Wind => "amb_wind",
            Ambience::Birds => "amb_birds",
            Ambience::Market => "amb_market",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// A piece of looped modal music: plucked strings, recorder and drone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    /// Lively, in D Dorian, for the street.
    Street,
    /// Slow and weighty, in 3/4, for the council.
    Council,
    /// Long lines in A minor, for elegy.
    Elegy,
}

impl Piece {
    pub fn file(self) -> &'static str {
        match self {
            Piece::Street => "music_street",
            Piece::Council => "music_council",
            Piece::Elegy => "music_elegy",
        }
    }
}

/// Every asset name the game uses.
pub fn asset_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Sound::all().into_iter().map(Sound::file).collect();
    names.extend(Ambience::ALL.iter().map(|a| a.file()));
    names.extend(
        [Piece::Street, Piece::Council, Piece::Elegy]
            .iter()
            .map(|p| p.file()),
    );
    names
}

/// Decoded samples: interleaved 16-bit, `channels` per frame, at `rate` Hz.
#[derive(Debug)]
pub struct Clip {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<i16>,
}

impl Clip {
    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels as usize
    }

    /// Left and right of one frame as floats in -1..1. A mono clip gives the same value on both sides.
    #[cfg(not(target_arch = "wasm32"))]
    fn stereo_frame(&self, frame: usize) -> (f32, f32) {
        let ch = self.channels as usize;
        let at = |c: usize| self.samples[frame * ch + c.min(ch - 1)] as f32 / 32768.0;
        (at(0), at(1))
    }
}

/// Decode an Ogg Vorbis file (or any container symphonia reads) to 16-bit samples.
pub fn decode(bytes: Vec<u8>) -> Result<Clip, String> {
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::errors::Error;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let stream = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("ogg");
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| e.to_string())?;
    let mut format = probed.format;
    let track = format.default_track().ok_or("no audio track")?;
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| e.to_string())?;

    let mut rate = 0;
    let mut channels = 0;
    let mut samples: Vec<i16> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(e.to_string()),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(e.to_string()),
        };
        let spec = *decoded.spec();
        rate = spec.rate;
        channels = spec.channels.count() as u16;
        let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buffer.copy_interleaved_ref(decoded);
        samples.extend(
            buffer
                .samples()
                .iter()
                .map(|&s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16),
        );
    }
    if rate == 0 || channels == 0 || samples.is_empty() {
        return Err("no audio decoded".into());
    }
    Ok(Clip {
        rate,
        channels,
        samples,
    })
}

/// Gain and pan for one voice, from a balance of left and right. The browser pans in WebAudio instead.
#[cfg(not(target_arch = "wasm32"))]
///
/// Mono voices use an equal-power pan: left squared plus right squared is always one. Stereo voices keep their
/// image and are balanced: the side away from the pan is turned down.
fn pan_gains(pan: f32, channels: u16) -> (f32, f32) {
    let pan = pan.clamp(-1.0, 1.0);
    if channels == 1 {
        let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        (angle.cos(), angle.sin())
    } else {
        ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0))
    }
}

/// Shared state. Both platforms use it; `output` is the only platform-specific part.
struct Inner {
    clips: HashMap<&'static str, Arc<Clip>>,
    output: Option<out::Output>,
    master: f32,
    music_volume: f32,
    effects_volume: f32,
    suspended: bool,
    ambience_want: [f32; 4],
    ambience_voice: [Option<VoiceId>; 4],
    music_want: Option<Piece>,
    music_voice: Option<(Piece, VoiceId)>,
    one_shots: VecDeque<VoiceId>,
}

impl Inner {
    fn new(clips: HashMap<&'static str, Arc<Clip>>, output: Option<out::Output>) -> Inner {
        Inner {
            clips,
            output,
            master: 1.0,
            music_volume: 0.7,
            effects_volume: 0.9,
            suspended: false,
            ambience_want: [0.0; 4],
            ambience_voice: [None; 4],
            music_want: None,
            music_voice: None,
            one_shots: VecDeque::new(),
        }
    }

    fn play(&mut self, sound: Sound, volume: f32, pan: f32) {
        if self.suspended {
            return;
        }
        let Some(output) = self.output.as_mut() else {
            return;
        };
        let file = sound.file();
        let Some(clip) = self.clips.get(file) else { return };
        let gain = volume.clamp(0.0, 1.0) * self.effects_volume * self.master;
        let pan = pan.clamp(-1.0, 1.0);
        if let Some(id) = output.start(file, clip, false, pan) {
            output.retune(id, gain, pan, ONE_SHOT_FADE);
            self.one_shots.push_back(id);
            while self.one_shots.len() > ONE_SHOT_LIMIT {
                if let Some(old) = self.one_shots.pop_front() {
                    output.stop(old, 0.05);
                }
            }
        }
    }

    fn set_ambience(&mut self, mix: &[(Ambience, f32)]) {
        self.ambience_want = [0.0; 4];
        for (ambience, weight) in mix {
            self.ambience_want[ambience.index()] = weight.clamp(0.0, 1.0);
        }
        self.sync(CROSSFADE);
    }

    fn set_music(&mut self, piece: Option<Piece>) {
        self.music_want = piece;
        self.sync(CROSSFADE);
    }

    fn set_volumes(&mut self, master: f32, music: f32, effects: f32) {
        self.master = master.clamp(0.0, 1.0);
        self.music_volume = music.clamp(0.0, 1.0);
        self.effects_volume = effects.clamp(0.0, 1.0);
        self.sync(VOLUME_FADE);
    }

    /// Bring every loop in line with the wanted ambience, music and volumes. Starts loops that are missing, and
    /// fades out the music that is no longer wanted. `fade` is the time to reach the new gains.
    fn sync(&mut self, fade: f32) {
        if self.suspended {
            return;
        }
        let Some(output) = self.output.as_mut() else {
            return;
        };
        let effects = self.effects_volume * self.master;
        let music = self.music_volume * self.master;

        for ambience in Ambience::ALL {
            let i = ambience.index();
            if let Some(clip) = self
                .clips
                .get(ambience.file())
                .filter(|_| self.ambience_voice[i].is_none())
            {
                self.ambience_voice[i] = output.start(ambience.file(), clip, true, 0.0);
            }
            if let Some(id) = self.ambience_voice[i] {
                output.retune(id, self.ambience_want[i] * effects, 0.0, fade);
            }
        }

        let current = self.music_voice.map(|(piece, _)| piece);
        if current != self.music_want {
            if let Some((_, id)) = self.music_voice.take() {
                output.stop(id, CROSSFADE);
            }
            if let Some(piece) = self.music_want
                && let Some(clip) = self.clips.get(piece.file())
                && let Some(id) = output.start(piece.file(), clip, true, 0.0)
            {
                self.music_voice = Some((piece, id));
            }
        }
        if let Some((_, id)) = self.music_voice {
            output.retune(
                id,
                music,
                0.0,
                if current == self.music_want {
                    fade
                } else {
                    CROSSFADE
                },
            );
        }
    }

    fn suspend(&mut self) {
        self.suspended = true;
        if let Some(output) = self.output.as_mut() {
            output.suspend();
        }
        self.ambience_voice = [None; 4];
        self.music_voice = None;
        self.one_shots.clear();
    }

    fn resume(&mut self) {
        self.suspended = false;
        if let Some(output) = self.output.as_mut() {
            output.resume();
        }
        self.sync(CROSSFADE);
    }
}

/// Every decoded sound, by asset name.
pub type Clips = HashMap<&'static str, Arc<Clip>>;

/// Reads and decodes every sound. On desktop this belongs on a thread of its own, because it takes a while.
pub async fn load_clips() -> Clips {
    let mut clips = HashMap::new();
    for name in asset_names() {
        let path = format!("audio/{name}.ogg");
        match crate::files::read(&path).await {
            Ok(bytes) => match decode(bytes) {
                Ok(clip) => {
                    clips.insert(name, Arc::new(clip));
                }
                Err(e) => log::warn!("audio {name} did not decode: {e}"),
            },
            Err(e) => log::warn!("audio {name} is missing: {e}"),
        }
    }
    clips
}

/// The game's audio. Create one with `Audio::new().await` and keep it for the whole session.
#[cfg(not(target_arch = "wasm32"))]
pub struct Audio {
    inner: Inner,
}

/// The game's audio. Create one with `Audio::new().await` and keep it for the whole session.
#[cfg(target_arch = "wasm32")]
pub struct Audio {
    inner: Rc<RefCell<Inner>>,
}

impl Audio {
    /// Reads and decodes every sound, then opens the output.
    pub async fn new() -> Audio {
        Audio::with_clips(load_clips().await)
    }

    /// Opens the output device on desktop.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_clips(clips: Clips) -> Audio {
        Audio {
            inner: Inner::new(clips, Some(out::Output::open())),
        }
    }

    /// The output starts at the first pointer press, touch or key.
    #[cfg(target_arch = "wasm32")]
    pub fn with_clips(clips: Clips) -> Audio {
        let inner = Rc::new(RefCell::new(Inner::new(clips, None)));
        out::install_unlock(inner.clone());
        Audio { inner }
    }

    fn with<R>(&mut self, f: impl FnOnce(&mut Inner) -> R) -> R {
        #[cfg(not(target_arch = "wasm32"))]
        {
            f(&mut self.inner)
        }
        #[cfg(target_arch = "wasm32")]
        {
            f(&mut self.inner.borrow_mut())
        }
    }

    /// Play a one-shot sound. `volume` is 0 to 1 on the effects bus, `pan` is -1 (left) to 1 (right).
    pub fn play(&mut self, sound: Sound, volume: f32, pan: f32) {
        self.with(|i| i.play(sound, volume, pan));
    }

    /// Set the ambience: each listed piece plays looped at its weight (0 to 1). Anything not listed fades out.
    /// Changes crossfade over about two seconds.
    pub fn ambience(&mut self, mix: &[(Ambience, f32)]) {
        self.with(|i| i.set_ambience(mix));
    }

    /// Set the music, or `None` for silence. A change crossfades over about two seconds.
    pub fn music(&mut self, piece: Option<Piece>) {
        self.with(|i| i.set_music(piece));
    }

    /// Set the master, music and effects volumes, each 0 to 1. Effects include the ambience.
    pub fn set_volumes(&mut self, master: f32, music: f32, effects: f32) {
        self.with(|i| i.set_volumes(master, music, effects));
    }

    /// Stop all sound and release the output, for losing focus or a hidden page. Call `resume` to start again.
    /// The ambience and music that were wanted start again on `resume`.
    pub fn suspend(&mut self) {
        self.with(|i| i.suspend());
    }

    /// Restart the output after `suspend`, with the ambience and music that were wanted.
    pub fn resume(&mut self) {
        self.with(|i| i.resume());
    }

    /// Whether an output exists and can make sound. False without a device, and in the browser before the first
    /// press.
    pub fn is_audible(&mut self) -> bool {
        self.with(|i| i.output.as_ref().is_some_and(|o| o.running()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod out {
    use super::*;
    use rodio::stream::{DeviceSinkBuilder, MixerDeviceSink};
    use rodio::{ChannelCount, Source};
    use std::num::NonZero;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::time::Duration;

    /// Control shared between the game thread and one voice in the audio thread.
    struct Control {
        gain: AtomicU32,
        pan: AtomicU32,
        tau: AtomicU32,
        stopping: AtomicBool,
    }

    impl Control {
        fn new() -> Control {
            Control {
                gain: AtomicU32::new(0f32.to_bits()),
                pan: AtomicU32::new(0f32.to_bits()),
                tau: AtomicU32::new(0.01f32.to_bits()),
                stopping: AtomicBool::new(false),
            }
        }

        fn set(&self, gain: f32, pan: f32, fade: f32) {
            self.gain.store(gain.to_bits(), Ordering::Relaxed);
            self.pan.store(pan.to_bits(), Ordering::Relaxed);
            // A fade of t seconds reaches about 98 per cent of the way in t, which is four time constants.
            self.tau
                .store((fade / 4.0).max(0.002).to_bits(), Ordering::Relaxed);
        }
    }

    pub struct Output {
        sink: Option<MixerDeviceSink>,
        controls: HashMap<VoiceId, Arc<Control>>,
        next: VoiceId,
    }

    impl Output {
        pub fn open() -> Output {
            Output {
                sink: open_sink(),
                controls: HashMap::new(),
                next: 1,
            }
        }

        pub fn running(&self) -> bool {
            self.sink.is_some()
        }

        /// Start a voice at silence. The caller then sets its gain with `retune`.
        pub fn start(
            &mut self,
            _key: &'static str,
            clip: &Arc<Clip>,
            looped: bool,
            pan: f32,
        ) -> Option<VoiceId> {
            let sink = self.sink.as_ref()?;
            // A voice whose source has ended is no longer shared with us, so its control can go.
            self.controls.retain(|_, c| Arc::strong_count(c) > 1);
            let control = Arc::new(Control::new());
            control.set(0.0, pan, 0.0);
            sink.mixer().add(Voice {
                clip: clip.clone(),
                looped,
                control: control.clone(),
                frame: 0,
                gain: 0.0,
                pan_bits: u32::MAX,
                pan_gains: (0.0, 0.0),
                side: 0,
                out: (0.0, 0.0),
                done: false,
            });
            let id = self.next;
            self.next += 1;
            self.controls.insert(id, control);
            Some(id)
        }

        pub fn retune(&mut self, id: VoiceId, gain: f32, pan: f32, fade: f32) {
            if let Some(control) = self.controls.get(&id) {
                control.set(gain, pan, fade);
            }
        }

        /// Fade a voice out over `fade` seconds and let it end.
        pub fn stop(&mut self, id: VoiceId, fade: f32) {
            if let Some(control) = self.controls.remove(&id) {
                let pan = f32::from_bits(control.pan.load(Ordering::Relaxed));
                control.set(0.0, pan, fade);
                control.stopping.store(true, Ordering::Relaxed);
            }
        }

        /// Release the device. Voices end with it.
        pub fn suspend(&mut self) {
            self.sink = None;
            self.controls.clear();
        }

        pub fn resume(&mut self) {
            if self.sink.is_none() {
                self.sink = open_sink();
            }
        }
    }

    fn open_sink() -> Option<MixerDeviceSink> {
        match DeviceSinkBuilder::from_default_device().and_then(|builder| builder.open_stream()) {
            Ok(mut sink) => {
                // A released device is expected when suspending, so rodio should not print about it.
                sink.log_on_drop(false);
                Some(sink)
            }
            Err(e) => {
                log::warn!("no audio output, the game will be silent: {e}");
                None
            }
        }
    }

    /// One playing sound: stereo samples from a clip, with gain and pan that move smoothly toward their targets.
    struct Voice {
        clip: Arc<Clip>,
        looped: bool,
        control: Arc<Control>,
        frame: usize,
        gain: f32,
        pan_bits: u32,
        pan_gains: (f32, f32),
        side: u8,
        out: (f32, f32),
        done: bool,
    }

    impl Iterator for Voice {
        type Item = f32;

        fn next(&mut self) -> Option<f32> {
            if self.side == 0 {
                if self.done {
                    return None;
                }
                if self.frame >= self.clip.frames() {
                    if self.looped && self.clip.frames() > 0 {
                        self.frame = 0;
                    } else {
                        self.done = true;
                        return None;
                    }
                }
                let target = f32::from_bits(self.control.gain.load(Ordering::Relaxed));
                let tau = f32::from_bits(self.control.tau.load(Ordering::Relaxed));
                let k = 1.0 - (-1.0 / (tau * self.clip.rate as f32)).exp();
                self.gain += (target - self.gain) * k;
                if self.control.stopping.load(Ordering::Relaxed) && self.gain < 1e-4 {
                    self.done = true;
                    return None;
                }
                let pan_bits = self.control.pan.load(Ordering::Relaxed);
                if pan_bits != self.pan_bits {
                    self.pan_bits = pan_bits;
                    self.pan_gains = pan_gains(f32::from_bits(pan_bits), self.clip.channels);
                }
                let (l, r) = self.clip.stereo_frame(self.frame);
                self.out = (l * self.pan_gains.0 * self.gain, r * self.pan_gains.1 * self.gain);
                self.side = 1;
                return Some(self.out.0);
            }
            self.side = 0;
            self.frame += 1;
            Some(self.out.1)
        }
    }

    impl Source for Voice {
        fn current_span_len(&self) -> Option<usize> {
            None
        }

        fn channels(&self) -> ChannelCount {
            NonZero::new(2).expect("two channels")
        }

        fn sample_rate(&self) -> rodio::SampleRate {
            NonZero::new(self.clip.rate).expect("a non-zero rate")
        }

        fn total_duration(&self) -> Option<Duration> {
            if self.looped {
                None
            } else {
                Some(Duration::from_secs_f64(
                    self.clip.frames() as f64 / self.clip.rate as f64,
                ))
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod out {
    use super::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{
        AudioBuffer, AudioBufferSourceNode, AudioContext, AudioScheduledSourceNode, GainNode,
        StereoPannerNode,
    };

    struct WebVoice {
        source: AudioBufferSourceNode,
        gain: GainNode,
        pan: StereoPannerNode,
    }

    pub struct Output {
        ctx: AudioContext,
        buffers: HashMap<&'static str, AudioBuffer>,
        voices: HashMap<VoiceId, WebVoice>,
        next: VoiceId,
    }

    impl Output {
        fn create() -> Option<Output> {
            let ctx = AudioContext::new().ok()?;
            Some(Output {
                ctx,
                buffers: HashMap::new(),
                voices: HashMap::new(),
                next: 1,
            })
        }

        pub fn running(&self) -> bool {
            true
        }

        fn buffer(&mut self, key: &'static str, clip: &Clip) -> Option<AudioBuffer> {
            if let Some(buffer) = self.buffers.get(key) {
                return Some(buffer.clone());
            }
            let frames = clip.frames() as u32;
            let buffer = self
                .ctx
                .create_buffer(clip.channels as u32, frames, clip.rate as f32)
                .ok()?;
            for channel in 0..clip.channels as usize {
                let mut data: Vec<f32> = (0..frames as usize)
                    .map(|frame| clip.samples[frame * clip.channels as usize + channel] as f32 / 32768.0)
                    .collect();
                buffer.copy_to_channel(&mut data, channel as i32).ok()?;
            }
            self.buffers.insert(key, buffer.clone());
            Some(buffer)
        }

        /// Start a voice at silence. The caller then sets its gain with `retune`.
        pub fn start(
            &mut self,
            key: &'static str,
            clip: &Arc<Clip>,
            looped: bool,
            pan: f32,
        ) -> Option<VoiceId> {
            let buffer = self.buffer(key, clip)?;
            let source = self.ctx.create_buffer_source().ok()?;
            source.set_buffer(Some(&buffer));
            source.set_loop(looped);
            let gain = self.ctx.create_gain().ok()?;
            gain.gain().set_value(0.0);
            let panner = self.ctx.create_stereo_panner().ok()?;
            panner.pan().set_value(pan);
            source.connect_with_audio_node(&gain).ok()?;
            gain.connect_with_audio_node(&panner).ok()?;
            panner.connect_with_audio_node(&self.ctx.destination()).ok()?;
            source.start().ok()?;
            let id = self.next;
            self.next += 1;
            self.voices.insert(
                id,
                WebVoice {
                    source,
                    gain,
                    pan: panner,
                },
            );
            Some(id)
        }

        pub fn retune(&mut self, id: VoiceId, gain: f32, pan: f32, fade: f32) {
            let Some(voice) = self.voices.get(&id) else { return };
            let now = self.ctx.current_time();
            let tau = (fade / 4.0).max(0.002) as f64;
            let _ = voice.gain.gain().set_target_at_time(gain, now, tau);
            voice.pan.pan().set_value(pan);
        }

        /// Fade a voice out over `fade` seconds and let it end.
        pub fn stop(&mut self, id: VoiceId, fade: f32) {
            let Some(voice) = self.voices.remove(&id) else {
                return;
            };
            let now = self.ctx.current_time();
            let _ = voice
                .gain
                .gain()
                .set_target_at_time(0.0, now, (fade / 4.0).max(0.002) as f64);
            let scheduled: &AudioScheduledSourceNode = voice.source.as_ref();
            let _ = scheduled.stop_with_when(now + fade as f64 + 0.05);
        }

        pub fn suspend(&mut self) {
            for (_, voice) in self.voices.drain() {
                let scheduled: &AudioScheduledSourceNode = voice.source.as_ref();
                let _ = scheduled.stop();
            }
            let _ = self.ctx.suspend();
        }

        pub fn resume(&mut self) {
            let _ = self.ctx.resume();
        }
    }

    /// Create the output on the first pointer press, touch or key, which browsers need before they allow audio.
    /// The listeners stay for the page's life: each one only checks whether the output already exists.
    pub fn install_unlock(inner: Rc<RefCell<Inner>>) {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        for event in ["pointerdown", "keydown", "touchend"] {
            let inner = inner.clone();
            let unlock = Closure::<dyn FnMut()>::new(move || {
                let mut inner = inner.borrow_mut();
                if inner.output.is_none() && !inner.suspended {
                    inner.output = Output::create();
                }
                inner.sync(0.0);
            });
            let _ = document.add_event_listener_with_callback(event, unlock.as_ref().unchecked_ref());
            unlock.forget();
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn asset_bytes(name: &str) -> Vec<u8> {
        let path = format!("{}/../../assets/audio/{name}.ogg", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    #[test]
    fn every_sound_has_a_decodable_file_within_the_level_limit() {
        for name in asset_names() {
            let clip = decode(asset_bytes(name)).unwrap_or_else(|e| panic!("{name} did not decode: {e}"));
            assert_eq!(clip.rate, RATE, "{name} is not at {RATE} Hz");
            assert!(
                clip.channels == 1 || clip.channels == 2,
                "{name} has {} channels",
                clip.channels
            );
            assert!(
                clip.frames() > RATE as usize / 100,
                "{name} is shorter than 10 ms"
            );
            let peak = clip.samples.iter().map(|s| (*s as i32).abs()).max().unwrap_or(0);
            // Minus one dBFS, the most the game allows, as a fraction of full scale in 16 bits.
            let limit = (32767.0 * 10f32.powf(-1.0 / 20.0)) as i32;
            assert!(
                peak <= limit,
                "{name} peaks at {peak} of 32767, above minus one dBFS"
            );
        }
    }

    #[test]
    fn looped_music_and_ambience_have_no_seam_jump() {
        let loops: Vec<&'static str> = Ambience::ALL
            .iter()
            .map(|a| a.file())
            .chain(
                [Piece::Street, Piece::Council, Piece::Elegy]
                    .iter()
                    .map(|p| p.file()),
            )
            .collect();
        for name in loops {
            let clip = decode(asset_bytes(name)).unwrap();
            let channels = clip.channels as usize;
            let mono: Vec<i32> = (0..clip.frames())
                .map(|f| clip.samples[f * channels] as i32)
                .collect();
            let wrap = (mono[0] - mono[mono.len() - 1]).abs() as f64;
            let mut steps: Vec<f64> = mono.windows(2).map(|w| (w[1] - w[0]).abs() as f64).collect();
            steps.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let p999 = steps[(steps.len() as f64 * 0.999) as usize];
            // A seamless loop joins as smoothly as the clip's own fastest ordinary steps. A click would be far more.
            assert!(
                wrap <= 2.0 * p999 + 2.0,
                "{name} jumps at its loop point: step {wrap}, 99.9th percentile {p999}"
            );
        }
    }

    #[test]
    fn audio_without_a_device_accepts_every_call() {
        let mut audio = pollster::block_on(Audio::new());
        audio.set_volumes(0.8, 0.6, 0.7);
        audio.play(Sound::UiTap, 1.0, -0.5);
        audio.play(Sound::Footstep(Surface::Timber, 7), 0.5, 0.9);
        audio.ambience(&[(Ambience::River, 1.0), (Ambience::Wind, 0.3)]);
        audio.music(Some(Piece::Council));
        audio.music(None);
        audio.suspend();
        audio.play(Sound::HeraldHorn, 1.0, 0.0);
        audio.resume();
        // Without a device nothing is audible, and that is not an error.
        let _ = audio.is_audible();
    }
}
