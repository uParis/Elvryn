//! Petits sons de l'interface : un tic pour un outil, une bulle pour une couleur, un souffle à
//! l'ouverture d'un panneau, un carillon quand le croquis est enregistré.
//!
//! Chaque son est synthétisé une fois en mémoire (des sinusoïdes qui glissent et s'éteignent) et
//! joué par Windows sans bloquer l'interface. Aucun fichier à côté de l'exécutable. Un nouveau
//! son coupe le précédent : ils sont trop courts pour qu'on l'entende.

use std::f32::consts::TAU;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// Un bouton, un outil, une option.
    Tick,
    /// Une couleur choisie.
    Pop,
    /// Un panneau qui s'ouvre, un autre qui se ferme.
    Open,
    Close,
    /// Un interrupteur que l'on allume ou éteint.
    On,
    Off,
    /// Le croquis est enregistré, ou l'image exportée.
    Saved,
    /// Une question ou une erreur.
    Alert,
}

impl Sound {
    const ALL: [Sound; 8] = [
        Sound::Tick,
        Sound::Pop,
        Sound::Open,
        Sound::Close,
        Sound::On,
        Sound::Off,
        Sound::Saved,
        Sound::Alert,
    ];

    /// Les notes du son : début, fréquences de départ et d'arrivée, durée du glissé, volume,
    /// extinction, longueur, part d'harmonique.
    fn notes(self) -> &'static [Note] {
        const fn n(at: f32, f0: f32, f1: f32, amp: f32, decay: f32, len: f32) -> Note {
            Note {
                at,
                f0,
                f1,
                glide: len * 0.6,
                amp,
                decay,
                len,
                harmonic: 0.0,
            }
        }
        const fn bell(at: f32, f: f32, amp: f32, decay: f32, len: f32) -> Note {
            Note {
                harmonic: 0.18,
                ..n(at, f, f, amp, decay, len)
            }
        }
        match self {
            Sound::Tick => const { &[n(0.0, 1750.0, 1650.0, 0.16, 0.007, 0.035)] },
            Sound::Pop => {
                const {
                    &[Note {
                        harmonic: 0.12,
                        ..n(0.0, 420.0, 860.0, 0.30, 0.026, 0.09)
                    }]
                }
            }
            Sound::Open => {
                const {
                    &[
                        n(0.0, 600.0, 900.0, 0.13, 0.060, 0.16),
                        n(0.0, 1200.0, 1800.0, 0.04, 0.040, 0.12),
                    ]
                }
            }
            Sound::Close => {
                const {
                    &[
                        n(0.0, 900.0, 600.0, 0.12, 0.050, 0.14),
                        n(0.0, 1800.0, 1200.0, 0.035, 0.035, 0.10),
                    ]
                }
            }
            Sound::On => {
                const {
                    &[
                        n(0.0, 1300.0, 1400.0, 0.15, 0.010, 0.04),
                        n(0.03, 1900.0, 1950.0, 0.10, 0.010, 0.04),
                    ]
                }
            }
            Sound::Off => {
                const {
                    &[
                        n(0.0, 1500.0, 1450.0, 0.13, 0.010, 0.04),
                        n(0.03, 1050.0, 1000.0, 0.11, 0.010, 0.04),
                    ]
                }
            }
            Sound::Saved => {
                const {
                    &[
                        bell(0.0, 1046.5, 0.12, 0.12, 0.35),
                        bell(0.075, 1568.0, 0.10, 0.16, 0.42),
                    ]
                }
            }
            Sound::Alert => {
                const {
                    &[
                        bell(0.0, 784.0, 0.13, 0.09, 0.25),
                        bell(0.085, 587.3, 0.12, 0.12, 0.32),
                    ]
                }
            }
        }
    }
}

struct Note {
    /// Début, en secondes.
    at: f32,
    /// Fréquence de départ et d'arrivée, en hertz, et durée du glissé de l'une à l'autre.
    f0: f32,
    f1: f32,
    glide: f32,
    /// Volume au départ, de 0 à 1.
    amp: f32,
    /// Temps pour que le volume tombe à un tiers environ.
    decay: f32,
    len: f32,
    /// Part de l'octave au-dessus : un peu de timbre de cloche.
    harmonic: f32,
}

const RATE: u32 = 44_100;
/// Le volume de tous les sons : discrets, sous la voix des notifications de Windows.
const VOLUME: f32 = 0.6;

static ENABLED: AtomicBool = AtomicBool::new(true);

/// Les réglages coupent ou rendent les sons.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

pub fn play(sound: Sound) {
    if ENABLED.load(Ordering::Relaxed) {
        #[cfg(not(target_family = "wasm"))]
        output(wav(sound));
        #[cfg(target_family = "wasm")]
        web::play(sound);
    }
}

#[cfg(not(target_family = "wasm"))]
/// Le fichier WAV du son, fabriqué au premier usage et gardé pour toute la vie du programme :
/// Windows le lit en mémoire pendant qu'il le joue.
fn wav(sound: Sound) -> &'static [u8] {
    static ALL: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    let all = ALL.get_or_init(|| Sound::ALL.iter().map(|s| render(s.notes())).collect());
    let i = Sound::ALL.iter().position(|s| *s == sound).unwrap_or(0);
    &all[i]
}

/// Les échantillons du son, de -1 à 1.
fn samples(notes: &[Note]) -> Vec<f32> {
    let rate = RATE as f32;
    let total = notes.iter().map(|n| n.at + n.len).fold(0.0, f32::max);
    let mut buf = vec![0.0f32; (total * rate).ceil() as usize];
    for note in notes {
        let start = (note.at * rate) as usize;
        let len = (note.len * rate) as usize;
        let mut phase = 0.0f32;
        for (i, out) in buf[start..].iter_mut().take(len).enumerate() {
            let t = i as f32 / rate;
            // glissé qui ralentit en arrivant
            let k = (t / note.glide).min(1.0);
            let f = note.f0 + (note.f1 - note.f0) * (1.0 - (1.0 - k) * (1.0 - k));
            phase = (phase + TAU * f / rate) % TAU;
            // attaque de 2 ms et fin de 4 ms : aucun clic au début ni à la fin
            let attack = (t / 0.002).min(1.0);
            let release = ((note.len - t) / 0.004).clamp(0.0, 1.0);
            let env = VOLUME * note.amp * attack * release * (-t / note.decay).exp();
            *out += env * (phase.sin() + note.harmonic * (2.0 * phase).sin());
        }
    }
    buf
}

#[cfg_attr(target_family = "wasm", allow(dead_code))]
fn render(notes: &[Note]) -> Vec<u8> {
    let buf = samples(notes);
    let data: Vec<u8> = buf
        .iter()
        .flat_map(|s| ((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes())
        .collect();
    let mut wav = Vec::with_capacity(44 + data.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data);
    wav
}

#[cfg(windows)]
fn output(wav: &'static [u8]) {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
    // SND_MEMORY : le « nom » est l'adresse du fichier en mémoire, qui vit jusqu'à la fin
    unsafe {
        PlaySoundW(
            wav.as_ptr().cast(),
            std::ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

#[cfg(not(any(windows, target_family = "wasm")))]
fn output(_: &'static [u8]) {}

/// Dans le navigateur : les mêmes échantillons, joués par la carte son de la page.
#[cfg(target_family = "wasm")]
mod web {
    use std::cell::RefCell;

    use web_sys::{AudioBuffer, AudioContext};

    use super::{RATE, Sound, samples};

    thread_local! {
        static AUDIO: RefCell<Option<(AudioContext, Vec<Option<AudioBuffer>>)>> = const { RefCell::new(None) };
    }

    pub fn play(sound: Sound) {
        AUDIO.with(|cell| {
            let mut cell = cell.borrow_mut();
            if cell.is_none() {
                let Ok(ctx) = AudioContext::new() else { return };
                *cell = Some((ctx, vec![None; Sound::ALL.len()]));
            }
            let Some((ctx, bufs)) = cell.as_mut() else {
                return;
            };
            let _ = ctx.resume();
            let i = Sound::ALL.iter().position(|s| *s == sound).unwrap_or(0);
            if bufs[i].is_none() {
                let mut data = samples(sound.notes());
                let Ok(buf) = ctx.create_buffer(1, data.len().max(1) as u32, RATE as f32) else {
                    return;
                };
                let _ = buf.copy_to_channel(&mut data, 0);
                bufs[i] = Some(buf);
            }
            let Some(buf) = &bufs[i] else { return };
            let Ok(src) = ctx.create_buffer_source() else {
                return;
            };
            src.set_buffer(Some(buf));
            let _ = src.connect_with_audio_node(&ctx.destination());
            let _ = src.start();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_a_short_audible_wav() {
        for s in Sound::ALL {
            let w = wav(s);
            assert_eq!(&w[..4], b"RIFF");
            assert_eq!(&w[8..16], b"WAVEfmt ");
            let data = u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize;
            assert_eq!(w.len(), 44 + data);
            let seconds = data as f32 / 2.0 / RATE as f32;
            assert!(seconds > 0.02 && seconds < 0.6, "{s:?} dure {seconds} s");
            let peak = w[44..]
                .chunks(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
                .max()
                .unwrap();
            // audible, mais discret
            assert!(peak > 1500 && peak < 10000, "{s:?} culmine à {peak}");
        }
    }

    #[test]
    fn sounds_start_and_end_in_silence() {
        for s in Sound::ALL {
            let w = wav(s);
            let first = i16::from_le_bytes([w[44], w[45]]);
            let n = w.len();
            let last = i16::from_le_bytes([w[n - 2], w[n - 1]]);
            assert!(first.abs() < 200 && last.abs() < 200, "{s:?}");
        }
    }
}
