//! Horizon PE: what older-format mods ask of the game besides its hooks, on every edition: which
//! world is open, for a mod that keeps something for each (Waymap's waypoints), and whether a
//! text field of a mod's own screen is being typed in, so a phone's keyboard comes up for it.
//!
//! The Mods edition's file of this name has these and its touch buttons and controller binds
//! for its built-in mods' keys; these two are the ones a mod a player adds may call.
use super::{Game, Screen};

/// What the mods said of their screens.
#[derive(Default)]
pub(super) struct ModKeys {
    /// The mod whose own screen is open says one of its text fields was tapped: the phone's
    /// keyboard is up for it (`native_mod_screen_typing`).
    typing: bool,
}

impl Game<'_> {
    /// The mod whose own screen is open (`native_mod_screen_open`) says whether the player is
    /// typing in one of its text fields: a tap on one, until a tap elsewhere. A phone has no
    /// keys until its keyboard is up, and the game can't see a mod's fields: with this it
    /// brings the keyboard up and puts it away (starling/touch `text_context`). What is typed
    /// reaches the mod as on a computer (`native_screen_char_typed_pre`, the key hooks).
    /// Called by older-format mods (Waymap's waypoint editor), so not by a build without one.
    #[allow(dead_code)]
    pub(super) fn native_mod_screen_typing(&mut self, mod_id: &str, typing: bool) {
        if self.native_mod_screen().is_some_and(|id| id == mod_id) {
            self.mod_keys.typing = typing;
        }
    }

    /// Which world is open, for a mod that keeps something for each (Waymap's waypoints):
    /// the kind and a name that is its alone. A shared world is ("shared", its id), the same
    /// on every phone and whoever hosts it; a world of this device ("world", its folder in
    /// `saves/`, where two worlds with one name still differ); a server ("server", its
    /// address). None when no world is open.
    ///
    /// The game joins its own worlds over a connection too, whose address is "local" for
    /// every one of them: a mod that went by the address kept one list for all of them.
    /// Called by older-format mods, so not by a build without one.
    #[allow(dead_code)]
    pub(super) fn native_world_key(&self) -> Option<(&'static str, String)> {
        if self.integrated.is_none() && self.remote.is_none() {
            return None;
        }
        if let Some(id) = self.shared_world_id() {
            return Some(("shared", id.to_owned()));
        }
        if let Some(server) = &self.integrated {
            // A server started without a save folder of its own goes by its world's name.
            let name = if server.save_folder.is_empty() {
                &server.world_name
            } else {
                &server.save_folder
            };
            return Some(("world", name.clone()));
        }
        let address = &self.remote.as_ref()?.session.address;
        // The game's own world, on its way out: no world of its own any more.
        (address != "local").then(|| ("server", address.clone()))
    }

    /// The shared world in play: none on this edition, which has no shared worlds. (The Shared
    /// Worlds editions have theirs in game/pocket/shared_worlds.rs.)
    #[allow(dead_code)]
    fn shared_world_id(&self) -> Option<&str> {
        None
    }

    /// Whether the open screen is a mod's own with one of its text fields being typed in. (Asked
    /// by the touch controls' keyboard, so not by a build without them.)
    #[allow(dead_code)]
    pub(super) fn mod_screen_typing(&mut self) -> bool {
        if self.screen != Screen::Mod {
            self.mod_keys.typing = false;
        }
        self.mod_keys.typing
    }
}
