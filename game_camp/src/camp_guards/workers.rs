//! Guard workers (V10 PG): at night each camp guard worker adds one more guard post.

use super::types::GuardPost;

/// Adds one extra guard post per guard worker, standing at the first guard post (the gate).
/// Does nothing when there is no guard post to stand at.
pub fn add_worker_posts(posts: &mut Vec<GuardPost>, workers: usize) {
    let Some(anchor) = posts.first().map(|p| (p.position, p.yaw)) else {
        return;
    };
    for i in 0..workers {
        posts.push(GuardPost::new(format!("guard_worker_{i}"), anchor.0, anchor.1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn workers_add_posts_at_the_gate() {
        let mut posts = vec![GuardPost::new("gate", Vec3::new(1.0, 0.0, 2.0), 0.5)];
        add_worker_posts(&mut posts, 2);
        assert_eq!(posts.len(), 3);
        assert_eq!(posts[2].id, "guard_worker_1");
        assert_eq!(posts[2].position, Vec3::new(1.0, 0.0, 2.0));
    }

    #[test]
    fn no_posts_means_no_workers_added() {
        let mut posts: Vec<GuardPost> = Vec::new();
        add_worker_posts(&mut posts, 2);
        assert!(posts.is_empty());
    }
}
