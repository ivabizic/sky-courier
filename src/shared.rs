use bevy::prelude::*;

#[derive(Component)]
pub struct WindZone {
    pub radius: f32,
    pub direction: Dir3,
    pub strength: f32,
}

impl WindZone {
    pub(crate) fn acceleration_at(&self, center: Vec3, position: Vec3) -> Option<Vec3> {
        (position.distance_squared(center) <= self.radius * self.radius)
            .then_some(*self.direction * self.strength)
    }
}

/// Markiert einen Landeplatz auf einem Dach.
#[derive(Component)]
pub struct LandingSpot {
    pub id: u32,
}

impl LandingSpot {
    pub(crate) const RADIUS: f32 = 1.2;
    pub(crate) const HALF_HEIGHT: f32 = 0.1;
}

#[derive(Component)]
pub(crate) struct HouseCollider {
    pub(crate) half_size: Vec3,
}

/// Ein Dorfbewohner. `home` ist sein Landing Spot.
#[derive(Component)]
pub struct Villager {
    pub name: String,
    pub home: Entity,
}

/// Ein Lieferauftrag von einem Landing Spot zu einem anderen.
#[derive(Clone, Debug)]
pub struct Order {
    pub from: Entity,
    pub to: Entity,
    pub weight: f32,
    pub fragile: bool,
    pub time_limit: f32,
}

/// Wird gesendet, sobald ein neuer Auftrag entsteht.
#[derive(Message)]
pub struct OrderCreated(pub Order);

#[derive(Message)]
pub struct OrderAccepted(pub Order);
