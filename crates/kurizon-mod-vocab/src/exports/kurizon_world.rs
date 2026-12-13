/// The structure box a piece's `bounding_box` answers, in world blocks.
pub use kurizon_core::bounding_box::BoundingBox;
pub use kurizon_core::equipment_slot::EquipmentSlot;
pub use kurizon_core::identifier::Identifier;
/// A level's key (`LevelDimension::Custom`).
pub use kurizon_core::level_key::LevelKey;
pub use kurizon_core::nbt::Compound;
pub use kurizon_core::nbt::Tag;
pub use kurizon_core::use_animation::UseAnimation;
pub use {
    kurizon_core::{
        connection_kind::ConnectionKind, dimension::Dimension as LevelDimension,
        neighbour_update::NeighbourUpdate,
    },
    kurizon_mod_runtime::attachments::{
        AttachmentCodec, AttachmentError, AttachmentForm, AttachmentPolicy, AttachmentStore,
        AttachmentType, AttachmentValue, AttachmentWrite, Holder,
    },
};
// hidden: the game's maps behind the store, not part of the mod surface
#[doc(hidden)]
pub use kurizon_mod_runtime::attachments::{AttachmentAccess, AttachmentHost, Attachments};
