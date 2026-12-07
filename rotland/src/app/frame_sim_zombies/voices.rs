use glam::Vec3;

use super::super::state::AudioState;

/// Plays ambient zombie groans and attack snarls (Godot ZombieVoices).
pub(crate) fn step_zombie_voices(
    dt: f32,
    z: &crate::zombies::Zombies,
    voices: Option<&mut game::ZombieVoices>,
    audio: &mut AudioState,
    player: Vec3,
    voice_zombies_scratch: &mut Vec<game::VoiceZombie>,
    voices_played: &mut u32,
) {
    if let (Some(voices), Some(a)) = (voices, audio.audio.as_mut()) {
        let mut list = std::mem::take(voice_zombies_scratch);
        list.clear();
        list.extend(z.list.iter().map(|q| {
            let state = if q.health.is_dead() {
                game::VoiceState::Dead
            } else {
                q.brain.state().into()
            };
            game::VoiceZombie::new(q.id, q.position, state)
        }));
        for ev in voices.update(dt, player, &list) {
            *voices_played += 1;
            a.play_at(&ev.sound_id, ev.position);
        }
        *voice_zombies_scratch = list;
    }
}
