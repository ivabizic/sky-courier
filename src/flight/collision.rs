use bevy::prelude::*;

use crate::{
    player::{PLAYER_HALF_SIZE, Player},
    shared::{HouseCollider, LandingSpot},
};

pub(super) type LandingPads<'w, 's> =
    Query<'w, 's, (Entity, &'static Transform), (With<LandingSpot>, Without<Player>)>;

pub(super) struct FlightContact {
    pub position: Vec3,
    pub pad: Option<Entity>,
    pub vertical_blocked: bool,
}

pub(super) fn resolve_motion(
    mut position: Vec3,
    movement: Vec3,
    houses: &Query<(&Transform, &HouseCollider), Without<Player>>,
    pads: &LandingPads,
) -> FlightContact {
    let mut pad = None;
    let mut vertical_blocked = false;

    // sweep each axis to nearest surface so rider can slide along walls
    // resolve height last so landing uses riders updated horizontal pos
    for axis in [0, 2, 1] {
        let mut sweep = AxisSweep {
            start: position[axis],
            end: position[axis] + movement[axis],
            positive: movement[axis] > 0.0,
            blocked: false,
        };

        for (transform, house) in houses {
            let half_size = house.half_size + Vec3::splat(PLAYER_HALF_SIZE);
            let min = transform.translation - half_size;
            let max = transform.translation + half_size;
            if (0..3).all(|other| {
                other == axis || (min[other] < position[other] && position[other] < max[other])
            }) {
                sweep.clip(min[axis], max[axis]);
            }
        }

        for (entity, transform) in pads {
            if let Some((min, max)) = pad_slice(position, transform.translation, axis)
                && sweep.clip(min, max)
                && axis == 1
                && !sweep.positive
            {
                pad = Some(entity);
            }
        }

        position[axis] = sweep.end;
        if axis == 1 {
            vertical_blocked = sweep.blocked;
        }
    }

    if position.y <= PLAYER_HALF_SIZE {
        position.y = PLAYER_HALF_SIZE;
        vertical_blocked = true;
    }

    FlightContact {
        position,
        pad,
        vertical_blocked,
    }
}

fn pad_slice(position: Vec3, center: Vec3, axis: usize) -> Option<(f32, f32)> {
    let offset = position - center;
    let half_height = LandingSpot::HALF_HEIGHT + PLAYER_HALF_SIZE;
    let radius_squared = LandingSpot::RADIUS * LandingSpot::RADIUS;
    let half_span = if axis == 1 {
        // riders center has to be over
        if offset.xz().length_squared() >= radius_squared {
            return None;
        }
        half_height
    } else {
        let span_squared = radius_squared - offset[2 - axis].powi(2);
        if position.y <= center.y - half_height
            || position.y >= center.y + half_height
            || span_squared <= 0.0
        {
            return None;
        }
        span_squared.sqrt()
    };
    Some((center[axis] - half_span, center[axis] + half_span))
}

struct AxisSweep {
    start: f32,
    end: f32,
    positive: bool,
    blocked: bool,
}

impl AxisSweep {
    fn clip(&mut self, min: f32, max: f32) -> bool {
        if self.positive && self.start <= min && self.end >= min {
            self.end = min;
        } else if !self.positive && self.start >= max && self.end <= max {
            self.end = max;
        } else {
            return false;
        }
        self.blocked = true;
        true
    }
}
