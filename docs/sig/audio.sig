audio/src/lib.rs
pub struct Audio { manager: Option<AudioManager<DefaultBackend>>, data: SoundData, clips: HashMap<String, Vec<StaticSoundData>>, listener: Vec3, forward: Vec3, master: f32, music: f32, sfx: f32, day: Option<StaticSoundHandle>, night: Option<StaticSoundHandle>, night_mix: Option<f32>, car_engine: Option<StaticSoundHandle>, car_engine_active: bool, rng: u64, played: u32, last_played: String }
Audio::new(muted: bool) -> Self // Opens the sound device and loads every sound. `muted` (tests, screenshots) opens nothing.
Audio::is_live(&self) -> bool
Audio::set_listener(&mut self, position: Vec3, forward: Vec3) // The camera: where sounds are heard from.
Audio::set_volumes(&mut self, master: f32, music: f32, sfx: f32) // Settings sliders (0..1).
Audio::play_at(&mut self, id: &str, at: Vec3) // A sound at a point in the world (AudioManager.PlayAt). Non-spatial sounds play in the ears.
Audio::play_ui(&mut self, id: &str) // A sound in the ears (AudioManager.PlayUi).
Audio::event(&mut self, name: &str, at: Option<Vec3>) // A named game event from sounds.json "events" (reload, pickup, levelUp...).
Audio::tick(&mut self, dt: f32, night: bool) // Once a frame: the day and night loops cross over with the clock.
Audio::set_car_engine(&mut self, active: bool, rpm: f32) // Drives the continuous RPM-pitched engine loop. `active = false` fades it out.
Audio::is_car_engine_active(&self) -> bool

audio/src/library.rs
pub struct SoundDef { files: Vec<String>, volume_db: f32, pitch_jitter: f32, max_distance: f32, spatial: bool, bus: String }
pub struct EventDef { sound: String, max_seconds: f32 }
pub struct SoundData { sounds: HashMap<String, SoundDef>, weapons: HashMap<String, HashMap<String, String>>, events: HashMap<String, EventDef> }
SoundData::from_repo() -> Result<Self, String>
SoundData::file_path(res: &str) -> std::path::PathBuf // "res://assets/audio/sfx/x.wav" -> the file in this checkout.
SoundData::weapon_sound(&self, weapon: &str, action: &str) -> Option<&str> // The sound a weapon makes for an action ("swing" or "shot").

audio/src/mix.rs
pub fn distance_db(distance: f32, max_distance: f32) -> Option<f32> // Volume change in decibels for a sound `distance` metres away that fades out at `max_distance`
pub fn pan(listener: Vec3, forward: Vec3, at: Vec3) -> f32 // -1 = left speaker, 1 = right speaker, from where the sound is relative to the camera's facing.
pub fn linear_to_db(v: f32) -> f32 // Linear volume (0..1) to decibels, for the settings sliders.
