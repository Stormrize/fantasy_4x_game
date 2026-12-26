use crate::world::events::action_messages::{
    Action, Clear, Cycle, NewTile, TileClickedEvent, WorldView,
};
use crate::world::events::app_messages::{AppNavigation, StartLocalGame};
use crate::world::events::render_action_messages::{
    RenderAttackEntity, RenderBuildEntity, RenderGatherEntity, RenderMoveEntity,
};
use crate::world::events::render_selection_messages::{
    RenderBoss, RenderBuilding, RenderFog, RenderResource, RenderSelectionClear, RenderTerrain,
    RenderUnit,
};
use bevy::app::App;

pub mod action_messages;
pub mod app_messages;
pub mod render_action_messages;
pub mod render_selection_messages;

pub trait AppMessageExt {
    fn register_all_messages(&mut self) -> &mut Self;
}

impl AppMessageExt for App {
    fn register_all_messages(&mut self) -> &mut Self {
        self.add_message::<TileClickedEvent>()
            // selection
            .add_message::<Cycle>()
            .add_message::<NewTile>()
            .add_message::<Clear>()
            // render selection messages
            .add_message::<RenderTerrain>()
            .add_message::<RenderResource>()
            .add_message::<RenderBuilding>()
            .add_message::<RenderBoss>()
            .add_message::<RenderUnit>()
            .add_message::<RenderFog>()
            .add_message::<RenderSelectionClear>()
            // action messages
            .add_message::<Action>()
            // general
            .add_message::<WorldView>()
            // render action messages
            .add_message::<RenderMoveEntity>()
            .add_message::<RenderAttackEntity>()
            .add_message::<RenderGatherEntity>()
            .add_message::<RenderBuildEntity>()
            // app flow
            .add_message::<AppNavigation>()
            .add_message::<StartLocalGame>()
    }
}
