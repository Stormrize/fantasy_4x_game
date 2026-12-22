use bevy::asset::{Asset, AssetServer, Handle, LoadState, UntypedHandle};
use bevy::platform::collections::HashMap;

fn handle_is_loaded(handle: &UntypedHandle, asset_server: &AssetServer) -> bool {
    match asset_server.get_load_state(handle.id()) {
        Some(LoadState::Loaded) => true,
        Some(LoadState::Failed(err)) => {
            eprintln!("Failed to load asset {:?}: {:?}", handle.id(), err);
            false
        }
        Some(state) => {
            eprintln!("Asset {:?} is not loaded yet: {:?}", handle.id(), state);
            false
        }
        None => {
            eprintln!("Asset {:?} has no load state", handle.id());
            true //false
        }
    }
}

/// Returns `true` only when every handle has finished loading.
pub fn all_handles_loaded<I>(handles: I, asset_server: &AssetServer) -> bool
where
    I: IntoIterator<Item = UntypedHandle>,
{
    handles
        .into_iter()
        .all(|handle| handle_is_loaded(&handle, asset_server))
}

/// Checks a list of `(key, handle)` pairs, e.g. raw race data handles.
pub fn all_data_loaded<T: Asset>(
    data: &[(crate::world::components::PlayerRace, Handle<T>)],
    asset_server: &AssetServer,
) -> bool {
    all_handles_loaded(
        data.iter().map(|(_, handle)| handle.clone().untyped()),
        asset_server,
    )
}

/// Checks every handle in a keyed map, e.g. fonts or localization tables.
pub fn all_values_loaded<K, T: Asset>(
    handles: &HashMap<K, Handle<T>>,
    asset_server: &AssetServer,
) -> bool {
    all_handles_loaded(
        handles.values().map(|handle| handle.clone().untyped()),
        asset_server,
    )
}
