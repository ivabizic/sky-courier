use bevy::prelude::*;

/// Markiert einen Landeplatz auf einem Dach.
#[derive(Component)]
pub struct LandingSpot {
    pub id: u32,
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

/// Speichert alle Aufträge, die noch angenommen werden können.
#[derive(Resource, Default)]
pub struct OpenOrders(pub Vec<Order>);

/// Speichert den aktuell angenommenen Auftrag.
#[derive(Resource, Default)]
pub struct ActiveOrder {
    pub order: Option<Order>,
    pub time_left: f32,
}

/// Speichert die Statistiken des Spielers.
#[derive(Resource, Default)]
pub struct PlayerStats {
    pub completed_deliveries: u32,
    pub money: u32,
}

/// Wird gesendet, wenn ein Auftrag angenommen wird.
#[derive(Message)]
pub struct OrderAccepted(pub Order);

/// Wird gesendet, wenn eine Lieferung erfolgreich abgeschlossen wurde.
#[derive(Message)]
pub struct DeliveryCompleted {
    pub reward: u32,
}

/// Wird gesendet, wenn eine Lieferung fehlschlägt.
#[derive(Message)]
pub struct DeliveryFailed;

/// Wird gesendet, sobald ein neuer Auftrag entsteht.
#[derive(Message)]
pub struct OrderCreated(pub Order);
