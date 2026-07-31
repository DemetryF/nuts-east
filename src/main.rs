use {
    bevy::{
        ecs::{
            lifecycle::{ComponentHook, HookContext},
            world::DeferredWorld,
        },
        prelude::*,
    },
    std::ops,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (init_assets, setup_hooks, setup).chain())
        .run();
}

#[derive(Resource, Deref)]
pub struct FighterAsset(Handle<WorldAsset>);

#[derive(Resource, Deref)]
pub struct TankAsset(Handle<WorldAsset>);

fn init_assets(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(TankAsset(
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/tank.glb")),
    ));

    commands.insert_resource(FighterAsset(
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/fighter.glb")),
    ));
}

#[derive(Component)]
pub struct Tank;

#[derive(Component)]
pub struct Fighter;

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(10., 10., 10.).looking_at(Vec3::ZERO, Dir3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 5000.0,
            ..default()
        },
        Transform::from_xyz(5.0, 10.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((Tank, Transform::from_xyz(3., 0., 0.)));
    commands.spawn((Tank, Transform::from_xyz(-3., 0., 0.)));
    commands.spawn((Fighter, Transform::from_xyz(3., 0., 5.)));
    commands.spawn((Fighter, Transform::from_xyz(-3., 0., 5.)));
}

fn setup_hooks(world: &mut World) {
    world
        .register_component_hooks::<Tank>()
        .on_add(insert_model::<TankAsset>());

    world
        .register_component_hooks::<Fighter>()
        .on_add(insert_model::<FighterAsset>());

    fn insert_model<R: Resource + ops::Deref<Target = Handle<WorldAsset>>>() -> ComponentHook {
        |mut world: DeferredWorld, HookContext { entity, .. }: HookContext| {
            let asset = world.get_resource::<R>().unwrap().deref().clone();

            world
                .commands()
                .entity(entity)
                .insert(WorldAssetRoot(asset));
        }
    }
}
