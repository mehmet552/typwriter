use rodio::Source;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

// Gerçek daktilo sesleri (Kullanıcının yüklediği ses dosyasından çıkarılan orijinal sesler)
static SOUND_KEY1: &[u8] = include_bytes!("../data/sounds/key1.wav");
static SOUND_KEY2: &[u8] = include_bytes!("../data/sounds/key2.wav");
static SOUND_KEY3: &[u8] = include_bytes!("../data/sounds/key3.wav");
static SOUND_KEY4: &[u8] = include_bytes!("../data/sounds/key4.wav");
static SOUND_KEY5: &[u8] = include_bytes!("../data/sounds/key5.wav");
static SOUND_KEY6: &[u8] = include_bytes!("../data/sounds/key6.wav");
static SOUND_SPACE: &[u8] = include_bytes!("../data/sounds/space.wav");
static SOUND_BACKSPACE: &[u8] = include_bytes!("../data/sounds/backspace.wav");
static SOUND_BELL: &[u8] = include_bytes!("../data/sounds/bell.wav");
static SOUND_RETURN: &[u8] = include_bytes!("../data/sounds/return.wav");

// Gerçek Şömine Sesi (Kullanıcının yüklediği orijinal şömine çıtırtı kaydı)
static SOUND_FIREPLACE: &[u8] = include_bytes!("../data/sounds/fireplace.wav");

// Gerçek Gece Sesi (Kullanıcının yüklediği orijinal gece atmosferi kaydı)
static SOUND_NIGHT: &[u8] = include_bytes!("../data/sounds/night.wav");

// Gerçek Yağmur Sesi (Kullanıcının yüklediği orijinal yağmur atmosferi kaydı)
static SOUND_RAIN: &[u8] = include_bytes!("../data/sounds/rain.wav");

// Gerçek Caz Sesi (Kullanıcının yüklediği orijinal vintage caz kaydı)
static SOUND_JAZZ: &[u8] = include_bytes!("../data/sounds/jazz.wav");

struct DecodedAudio {
    channels: u16,
    sample_rate: u32,
    samples: Arc<Vec<f32>>,
}

impl DecodedAudio {
    fn empty() -> Self {
        Self {
            channels: 1,
            sample_rate: 44100,
            samples: Arc::new(Vec::new()),
        }
    }

    fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    fn to_buffer(&self) -> rodio::buffer::SamplesBuffer<f32> {
        rodio::buffer::SamplesBuffer::new(
            self.channels,
            self.sample_rate,
            self.samples.as_slice().to_vec(),
        )
    }
}

fn decode_wav(bytes: &'static [u8]) -> DecodedAudio {
    if let Ok(decoder) = rodio::Decoder::new(std::io::Cursor::new(bytes)) {
        let channels = decoder.channels();
        let sample_rate = decoder.sample_rate();
        let samples: Vec<f32> = decoder.convert_samples::<f32>().collect();
        return DecodedAudio {
            channels,
            sample_rate,
            samples: Arc::new(samples),
        };
    }
    DecodedAudio::empty()
}

#[allow(dead_code)]
pub struct SoundManager {
    audio_output: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    ambient_sink: RefCell<Option<rodio::Sink>>,
    key_sounds: Vec<DecodedAudio>,
    space_sound: DecodedAudio,
    enter_sound: DecodedAudio,
    backspace_sound: DecodedAudio,
    bell_sound: DecodedAudio,
    ambient_sounds: HashMap<String, DecodedAudio>,
    typing_enabled: Cell<bool>,
    ambient_volume: Cell<f32>,
    current_click: Cell<usize>,
}

#[allow(dead_code)]
impl SoundManager {
    pub fn new() -> Self {
        let audio_output = match rodio::OutputStream::try_default() {
            Ok(output) => Some(output),
            Err(err) => {
                eprintln!("Audio output unavailable, running muted: {err}");
                None
            }
        };

        // 1. Orijinal Daktilo Tuş Sesleri (6 varyasyon)
        let mut key_sounds = vec![
            decode_wav(SOUND_KEY1),
            decode_wav(SOUND_KEY2),
            decode_wav(SOUND_KEY3),
            decode_wav(SOUND_KEY4),
            decode_wav(SOUND_KEY5),
            decode_wav(SOUND_KEY6),
        ];
        key_sounds.retain(|s| !s.is_empty());

        // 2. Boşluk, Geri, Satır Başı (Başa kaydırma ve tik sesi), Satır Sonu Zili
        let space_sound = decode_wav(SOUND_SPACE);
        let backspace_sound = decode_wav(SOUND_BACKSPACE);
        let enter_sound = decode_wav(SOUND_RETURN);
        let bell_sound = decode_wav(SOUND_BELL);

        // 3. Atmosfer Ortam Sesleri
        let mut ambient_sounds = HashMap::new();

        // Şömine: Kullanıcının yüklediği gerçek şömine çıtırtısı (kesintisiz dikişsiz döngü)
        let fireplace_audio = decode_wav(SOUND_FIREPLACE);
        if !fireplace_audio.is_empty() {
            ambient_sounds.insert("Fireplace".to_string(), fireplace_audio);
        }

        // Yağmur: Kullanıcının yüklediği gerçek yağmur atmosferi (kesintisiz döngü)
        let rain_audio = decode_wav(SOUND_RAIN);
        if !rain_audio.is_empty() {
            ambient_sounds.insert("Rain".to_string(), rain_audio);
        }

        // Gece: Kullanıcının yüklediği gerçek gece atmosferi (kesintisiz döngü)
        let night_audio = decode_wav(SOUND_NIGHT);
        if !night_audio.is_empty() {
            ambient_sounds.insert("Night".to_string(), night_audio);
        }

        // Caz: Kullanıcının yüklediği gerçek vintage caz kaydı (kesintisiz döngü)
        let jazz_audio = decode_wav(SOUND_JAZZ);
        if !jazz_audio.is_empty() {
            ambient_sounds.insert("Jazz".to_string(), jazz_audio);
        }

        Self {
            audio_output,
            ambient_sink: RefCell::new(None),
            key_sounds,
            space_sound,
            enter_sound,
            backspace_sound,
            bell_sound,
            ambient_sounds,
            typing_enabled: Cell::new(true),
            ambient_volume: Cell::new(1.0),
            current_click: Cell::new(0),
        }
    }

    fn play_oneshot(&self, audio: &DecodedAudio) {
        if !self.typing_enabled.get() || audio.is_empty() {
            return;
        }
        if let Some((_, stream_handle)) = &self.audio_output {
            let source = audio.to_buffer();
            let _ = stream_handle.play_raw(source.convert_samples());
        }
    }

    pub fn play_key_click(&self) {
        if self.key_sounds.is_empty() {
            return;
        }
        let idx = self.current_click.get();
        self.play_oneshot(&self.key_sounds[idx]);
        self.current_click
            .set((idx + 1) % self.key_sounds.len());
    }

    pub fn play_space(&self) {
        self.play_oneshot(&self.space_sound);
    }

    pub fn play_enter(&self) {
        self.play_oneshot(&self.enter_sound);
    }

    pub fn play_backspace(&self) {
        self.play_oneshot(&self.backspace_sound);
    }

    pub fn play_bell(&self) {
        self.play_oneshot(&self.bell_sound);
    }

    fn stop_ambient(&self) {
        if let Some(sink) = self.ambient_sink.borrow().as_ref() {
            sink.stop();
        }
        *self.ambient_sink.borrow_mut() = None;
    }

    pub fn set_atmosphere(&self, atm: crate::atmosphere::Atmosphere) {
        self.stop_ambient();
        let Some((_, stream_handle)) = &self.audio_output else {
            return;
        };
        let key = format!("{:?}", atm);
        if let Some(audio) = self.ambient_sounds.get(&key) {
            if let Ok(sink) = rodio::Sink::try_new(stream_handle) {
                let source = audio.to_buffer();
                sink.append(source.repeat_infinite());
                sink.set_volume(self.ambient_volume.get());
                *self.ambient_sink.borrow_mut() = Some(sink);
            }
        }
    }

    pub fn set_ambient_volume(&self, vol: f32) {
        let vol = vol.clamp(0.0, 1.0);
        self.ambient_volume.set(vol);
        if let Some(sink) = self.ambient_sink.borrow().as_ref() {
            sink.set_volume(vol);
        }
    }

    pub fn ambient_volume(&self) -> f32 {
        self.ambient_volume.get()
    }

    pub fn set_typing_enabled(&self, enabled: bool) {
        self.typing_enabled.set(enabled);
    }

    pub fn is_typing_enabled(&self) -> bool {
        self.typing_enabled.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_wav_assets_decode() {
        let assets = [
            SOUND_KEY1,
            SOUND_KEY2,
            SOUND_KEY3,
            SOUND_KEY4,
            SOUND_KEY5,
            SOUND_KEY6,
            SOUND_SPACE,
            SOUND_BACKSPACE,
            SOUND_BELL,
            SOUND_RETURN,
            SOUND_FIREPLACE,
            SOUND_NIGHT,
            SOUND_RAIN,
            SOUND_JAZZ,
        ];
        for bytes in assets {
            let decoded = decode_wav(bytes);
            assert!(!decoded.is_empty());
            assert!(decoded.channels > 0);
            assert!(decoded.sample_rate > 0);
        }
    }
}
