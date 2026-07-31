use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (init_assets, setup).chain())
        .run();
}

#[derive(Resource)]
pub struct FighterAsset(Handle<WorldAsset>);

#[derive(Resource)]
pub struct TankAsset(Handle<WorldAsset>);

fn init_assets(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(TankAsset(
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/tank.glb")),
    ));

    commands.insert_resource(FighterAsset(
        asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/fighter.glb")),
    ));
}

fn setup(fighter: Res<FighterAsset>, tank: Res<TankAsset>, mut commands: Commands) {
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

    commands.spawn((
        WorldAssetRoot(tank.0.clone()),
        Transform::from_xyz(3., 0., 0.),
    ));

    commands.spawn((
        WorldAssetRoot(fighter.0.clone()),
        Transform::from_xyz(3., 0., 5.),
    ));

    commands.spawn((
        WorldAssetRoot(tank.0.clone()),
        Transform::from_xyz(-3., 0., 0.),
    ));

    commands.spawn((
        WorldAssetRoot(fighter.0.clone()),
        Transform::from_xyz(-3., 0., 5.),
    ));
}
