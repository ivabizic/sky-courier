use std::f32::consts::TAU;

use bevy::{
    asset::AssetEventSystems,
    camera::visibility::{NoFrustumCulling, VisibilitySystems},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use crate::{city::ActiveOrder, shared::LandingSpot, ui::camera::FollowCamera};

const SEGMENTS: usize = 96;
const PAD_VERTICAL_OFFSET: f32 = 0.16;
const RISE_PER_HORIZONTAL_UNIT: f32 = 0.15;
const MIN_RISE: f32 = 0.7;
const MAX_RISE: f32 = 3.5;

const SWAY_AMPLITUDE: f32 = 0.22;
const RIPPLE_WAVELENGTH: f32 = 9.0;
const MIN_RIPPLE_CYCLES: f32 = 0.8;
const MAX_RIPPLE_CYCLES: f32 = 8.0;
const RIPPLE_CYCLES_PER_SECOND: f32 = 0.32;

const MIDPOINT_HALF_WIDTH: f32 = 0.32;
const END_WIDTH_FRACTION: f32 = 0.22;
const WIDTH_PULSE_FRACTION: f32 = 0.08;
const BASE_OPACITY_SCALE: f32 = 0.64;
const OPACITY_PULSE_AMPLITUDE: f32 = 0.16;
const MIDPOINT_OPACITY_BOOST: f32 = 0.20;
const EDGE_TINT: Color = Color::srgb(0.65, 0.38, 0.98);
const CORE_TINT: Color = Color::srgb(0.91, 0.76, 1.0);

// Width offset and opacity across the ribbon, from one feathered edge to the other.
const PROFILE: [(f32, f32); 7] = [
    (-1.0, 0.0),
    (-0.55, 0.14),
    (-0.22, 0.43),
    (0.0, 0.67),
    (0.22, 0.43),
    (0.55, 0.14),
    (1.0, 0.0),
];
const VERTEX_COUNT: usize = (SEGMENTS + 1) * PROFILE.len();
const INDICES_PER_QUAD: usize = 6;

pub(crate) struct DeliveryTrailPlugin;

impl Plugin for DeliveryTrailPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_delivery_trail).add_systems(
            PostUpdate,
            update_delivery_trail
                .after(TransformSystems::Propagate)
                .before(AssetEventSystems)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

#[derive(Component)]
pub(super) struct DeliveryTrailOrigin;

#[derive(Component)]
struct DeliveryTrail;

fn spawn_delivery_trail(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let columns = PROFILE.len() as u16;
    let mut indices = Vec::with_capacity(SEGMENTS * (PROFILE.len() - 1) * INDICES_PER_QUAD);
    for row in 0..SEGMENTS as u16 {
        for column in 0..columns - 1 {
            let a = row * columns + column;
            let b = a + columns;
            indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_indices(Indices::U16(indices))
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; VERTEX_COUNT])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0; 4]; VERTEX_COUNT]);

    commands.spawn((
        Name::new("Delivery Trail"),
        DeliveryTrail,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        })),
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
    ));
}

fn update_delivery_trail(
    time: Res<Time>,
    active: Res<ActiveOrder>,
    origin: Query<&GlobalTransform, With<DeliveryTrailOrigin>>,
    pads: Query<&GlobalTransform, With<LandingSpot>>,
    camera: Query<&GlobalTransform, With<FollowCamera>>,
    trail: Single<(&Mesh3d, &mut Visibility), With<DeliveryTrail>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (handle, mut visibility) = trail.into_inner();
    let destination = active
        .order
        .as_ref()
        .filter(|_| !active.failed)
        .and_then(|order| pads.get(order.to).ok());

    let (Some(pad), Ok(origin), Ok(camera)) = (destination, origin.single(), camera.single())
    else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let end = pad.transform_point(Vec3::Y * PAD_VERTICAL_OFFSET);
    let Some(mut mesh) = meshes.get_mut(handle.id()) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };

    shape_ribbon(
        &mut mesh,
        origin.translation(),
        end,
        camera,
        time.elapsed_secs(),
    );
    visibility.set_if_neq(Visibility::Inherited);
}

fn shape_ribbon(mesh: &mut Mesh, start: Vec3, end: Vec3, camera: &GlobalTransform, seconds: f32) {
    let span = end - start;
    let flat_distance = Vec2::new(span.x, span.z).length();
    let rise = (flat_distance * RISE_PER_HORIZONTAL_UNIT).clamp(MIN_RISE, MAX_RISE);
    let sway = span.cross(Vec3::Y).normalize_or_zero() * SWAY_AMPLITUDE;
    let waves = (span.length() / RIPPLE_WAVELENGTH).clamp(MIN_RIPPLE_CYCLES, MAX_RIPPLE_CYCLES);
    let edge = EDGE_TINT.to_linear();
    let core = CORE_TINT.to_linear();
    let mut positions = Vec::with_capacity(VERTEX_COUNT);
    let mut colors = Vec::with_capacity(VERTEX_COUNT);
    let mut previous_side = Vec3::ZERO;

    for row in 0..=SEGMENTS {
        let t = row as f32 / SEGMENTS as f32;
        // The parabola peaks at one halfway along the trail.
        let bow = 4.0 * t * (1.0 - t);
        let phase = TAU * (waves * t - seconds * RIPPLE_CYCLES_PER_SECOND);
        let ripple = phase.sin();
        let center = start.lerp(end, t) + Vec3::Y * (rise * bow) + sway * (bow * ripple);
        let tangent = span + Vec3::Y * (4.0 * rise * (1.0 - 2.0 * t));

        // Face the camera and keep the strip from twisting when viewed end-on.
        let facing = tangent.cross(camera.translation() - center);
        let mut side = facing.try_normalize().unwrap_or(*camera.right());
        if side.dot(previous_side) < 0.0 {
            side = -side;
        }
        previous_side = side;

        let width_fraction = END_WIDTH_FRACTION + (1.0 - END_WIDTH_FRACTION) * bow;
        let half_width =
            MIDPOINT_HALF_WIDTH * width_fraction * (1.0 + WIDTH_PULSE_FRACTION * ripple);
        let opacity_scale = BASE_OPACITY_SCALE
            + OPACITY_PULSE_AMPLITUDE * phase.cos()
            + MIDPOINT_OPACITY_BOOST * bow;
        for (offset, opacity) in PROFILE {
            positions.push((center + side * (half_width * offset)).to_array());
            let tint = edge.mix(&core, 1.0 - offset.abs());
            colors.push([tint.red, tint.green, tint.blue, opacity * opacity_scale]);
        }
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;
    use crate::shared::Order;

    #[test]
    fn trail_tracks_the_active_delivery_until_it_ends() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ActiveOrder>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins((TransformPlugin, DeliveryTrailPlugin));

        let world = app.world_mut();
        let start = Vec3::new(1.0, 2.0, 3.0);
        world.spawn((DeliveryTrailOrigin, Transform::from_translation(start)));
        world.spawn((FollowCamera, Transform::from_xyz(0.0, 5.0, 12.0)));
        let pad_position = Vec3::new(8.0, 3.1, -6.0);
        let pad = world
            .spawn((
                LandingSpot { id: 0 },
                Transform::from_translation(pad_position),
            ))
            .id();

        app.update();
        let world = app.world_mut();
        let trail = world
            .query_filtered::<Entity, With<DeliveryTrail>>()
            .single(world)
            .unwrap();
        assert_eq!(world.get::<Visibility>(trail), Some(&Visibility::Hidden));

        let order = Order {
            from: pad,
            to: pad,
            weight: 1.0,
            fragile: false,
            time_limit: 60.0,
        };
        world.resource_mut::<ActiveOrder>().order = Some(order.clone());
        app.update();
        let world = app.world_mut();
        assert_eq!(world.get::<Visibility>(trail), Some(&Visibility::Inherited));
        let mesh = world
            .resource::<Assets<Mesh>>()
            .get(world.get::<Mesh3d>(trail).unwrap().id())
            .unwrap();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("trail is missing its positions");
        };
        let center = PROFILE.len() / 2;
        assert_eq!(positions[center], start.to_array());
        assert_eq!(
            positions[SEGMENTS * PROFILE.len() + center],
            (pad_position + Vec3::Y * PAD_VERTICAL_OFFSET).to_array()
        );

        world.resource_mut::<ActiveOrder>().failed = true;
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(trail),
            Some(&Visibility::Hidden)
        );

        app.insert_resource(ActiveOrder {
            order: Some(order),
            ..default()
        });
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(trail),
            Some(&Visibility::Inherited)
        );
        app.world_mut().resource_mut::<ActiveOrder>().order = None;
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(trail),
            Some(&Visibility::Hidden)
        );
    }
}
