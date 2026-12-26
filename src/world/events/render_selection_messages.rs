use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Message)]
pub struct RenderTerrain {
    pub pos: IVec2,
}

#[derive(Message)]
pub struct RenderBoss {
    pub pos: IVec2,
}

#[derive(Message)]
pub struct RenderResource {
    pub pos: IVec2,
}

#[derive(Message)]
pub struct RenderBuilding {
    pub pos: IVec2,
    /// Tiles covered by the building's control radius (already filtered by
    /// gameplay rules). Falls back to `[pos]` when no radius is available.
    pub tiles: Vec<IVec2>,
}

#[derive(Message)]
pub struct RenderUnit {
    pub pos: IVec2,
    /// Tiles the selected unit can move to. Falls back to `[pos]` for foreign
    /// units or when there is nowhere to go.
    pub tiles: Vec<IVec2>,
}

#[derive(Message)]
pub struct RenderFog {
    pub pos: IVec2,
}

#[derive(Message)]
pub struct RenderSelectionClear;

#[derive(SystemParam)]
pub struct RenderMessages<'w> {
    pub terrain: MessageWriter<'w, RenderTerrain>,
    pub resource: MessageWriter<'w, RenderResource>,
    pub building: MessageWriter<'w, RenderBuilding>,
    pub boss: MessageWriter<'w, RenderBoss>,
    pub unit: MessageWriter<'w, RenderUnit>,
    pub fog: MessageWriter<'w, RenderFog>,
}
