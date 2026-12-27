//! The recipe packets of 1.21.2 to 1.21.11 (update_recipes, recipe_book_add and place_ghost_recipe).
//!
//! Their layout is already 26.3's — only the ids inside differ: the slot display kinds are numbered
//! six ways across those releases (eight kinds where this game has eleven), and the items, item
//! lists and data components a display names are the older release's registries. Reading the body
//! with the server's ids and writing it with the pinned ones brings all of them to this game's
//! numbering, which is what the game decodes the packet with.
//!
//! Through 1.21.4 a smithing preview names its trim template as a display, not as a trim pattern id:
//! the trim patterns guard the caller holds maps those items ([`super::ids::trim_pattern`]).
use super::ids::{self, Way};
use crate::{
    Result,
    adapter::session::Session,
    buf::{Codec, Reader, Writer},
    ids as packet_ids,
    packets::recipes::{PlaceGhostRecipe, RecipeBookAdd, UpdateRecipes},
};

/// The body of the recipe packet `id` (a pinned packet id): decoded with the server's ids and
/// written with this game's.
pub(super) fn clientbound(session: &Session, id: i32, payload: &[u8]) -> Result<Vec<u8>> {
    use packet_ids::play::clientbound as cb;
    let Some(ids) = session.version.ids() else {
        return Ok(payload.to_vec());
    };
    let packet = {
        let _server = ids::renumbering(ids, Way::Up);
        let mut r = Reader::new(payload);
        let packet = match id {
            cb::UPDATE_RECIPES => Packet::UpdateRecipes(UpdateRecipes::read(&mut r)?),
            cb::PLACE_GHOST_RECIPE => Packet::PlaceGhostRecipe(PlaceGhostRecipe::read(&mut r)?),
            cb::RECIPE_BOOK_ADD => Packet::RecipeBookAdd(RecipeBookAdd::read(&mut r)?),
            _ => return Ok(payload.to_vec()),
        };
        if r.remaining() != 0 {
            return Err(crate::Error::new(format!(
                "recipe packet {id} had {} bytes left",
                r.remaining()
            )));
        }
        packet
    };
    let mut w = Writer::new();
    {
        let _pinned = ids::unrenumbered();
        match &packet {
            Packet::UpdateRecipes(p) => UpdateRecipes::write(p, &mut w),
            Packet::PlaceGhostRecipe(p) => PlaceGhostRecipe::write(p, &mut w),
            Packet::RecipeBookAdd(p) => RecipeBookAdd::write(p, &mut w),
        }
    }
    Ok(w.data)
}

/// The three packets, read with one guard and written with another.
enum Packet {
    UpdateRecipes(UpdateRecipes),
    PlaceGhostRecipe(PlaceGhostRecipe),
    RecipeBookAdd(RecipeBookAdd),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        State,
        adapter::ServerVersion,
        packets::recipes::{HolderSet, SlotDisplay, UpdateRecipes},
    };

    /// A recipe generation of every display kind 1.21.4 has, over items it also has.
    fn recipes() -> UpdateRecipes {
        UpdateRecipes {
            properties: vec![("minecraft:test".to_owned(), vec![1, 2, 3])],
            stonecutter: vec![
                (HolderSet::Items(vec![1, 2]), SlotDisplay::Empty),
                (HolderSet::Items(vec![3]), SlotDisplay::AnyFuel),
                (HolderSet::Items(vec![4]), SlotDisplay::Item(2)),
                (
                    HolderSet::Items(vec![1, 4]),
                    SlotDisplay::Composite(vec![SlotDisplay::Item(3), SlotDisplay::Empty]),
                ),
            ],
        }
    }

    /// `recipes` as 1.21.4 sends it: its slot display kinds and item ids.
    fn as_1_21_4(packet: &UpdateRecipes) -> Vec<u8> {
        let ids = ServerVersion::V1_21_4.ids().unwrap();
        let mut w = Writer::new();
        let _down = ids::renumbering(ids, Way::Down);
        UpdateRecipes::write(packet, &mut w);
        w.data
    }

    /// `packet` as this game writes it.
    fn as_pinned(packet: &UpdateRecipes) -> Vec<u8> {
        let mut w = Writer::new();
        let _pinned = ids::unrenumbered();
        UpdateRecipes::write(packet, &mut w);
        w.data
    }

    #[test]
    fn a_one_21_four_recipe_generation_reaches_the_game_as_the_pinned_one() {
        let session = Session::new(ServerVersion::V1_21_4);
        let id = packet_ids::play::clientbound::UPDATE_RECIPES;
        let (translated_id, body) =
            super::super::clientbound(&session, State::Play, id, &as_1_21_4(&recipes()))
                .unwrap()
                .unwrap();
        assert_eq!(translated_id, id);
        let body = body.unwrap();
        // The game reads the body with no renumbering: it must be the pinned encoding itself.
        assert_eq!(body, as_pinned(&recipes()));
        assert_eq!(
            UpdateRecipes::read(&mut Reader::new(&body)).unwrap(),
            recipes()
        );
    }

    #[test]
    fn a_one_21_eleven_recipe_generation_is_rewritten_too() {
        // 1.21.11 numbers the slot display kinds as 1.21.4 does, but not the items: both are read.
        let session = Session::new(ServerVersion::V1_21_11);
        let id = packet_ids::play::clientbound::UPDATE_RECIPES;
        let mut w = Writer::new();
        let _down = ids::renumbering(ServerVersion::V1_21_11.ids().unwrap(), Way::Down);
        UpdateRecipes::write(&recipes(), &mut w);
        let body = super::super::clientbound(&session, State::Play, id, &w.data)
            .unwrap()
            .unwrap()
            .1
            .unwrap();
        assert_eq!(body, as_pinned(&recipes()));
    }

    #[test]
    fn a_current_servers_recipe_generation_passes_byte_for_byte() {
        let session = Session::new(ServerVersion::Current);
        let id = packet_ids::play::clientbound::UPDATE_RECIPES;
        let pinned = as_pinned(&recipes());
        // A current server's recipes are this game's own: the packet is not rewritten.
        assert_eq!(super::clientbound(&session, id, &pinned).unwrap(), pinned);
    }
}
