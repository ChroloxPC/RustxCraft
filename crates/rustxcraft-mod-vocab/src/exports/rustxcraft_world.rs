/// The structure box a piece's `bounding_box` answers, in world blocks.
pub use rustxcraft_core::bounding_box::BoundingBox;
pub use rustxcraft_core::equipment_slot::EquipmentSlot;
pub use rustxcraft_core::identifier::Identifier;
/// A level's key (`LevelDimension::Custom`).
pub use rustxcraft_core::level_key::LevelKey;
pub use rustxcraft_core::nbt::Compound;
pub use rustxcraft_core::nbt::Tag;
pub use rustxcraft_core::use_animation::UseAnimation;
pub use {
    rustxcraft_core::{
        connection_kind::ConnectionKind, dimension::Dimension as LevelDimension,
        neighbour_update::NeighbourUpdate,
    },
    rustxcraft_mod_runtime::attachments::{
        AttachmentCodec, AttachmentError, AttachmentForm, AttachmentPolicy, AttachmentStore,
        AttachmentType, AttachmentValue, AttachmentWrite, Holder,
    },
};
// hidden: the game's maps behind the store, not part of the mod surface
#[doc(hidden)]
pub use rustxcraft_mod_runtime::attachments::{AttachmentAccess, AttachmentHost, Attachments};
