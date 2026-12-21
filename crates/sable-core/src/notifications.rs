mod device_activity;
mod media;
mod pusher;
mod view;

pub(crate) use device_activity::set_device_activity;
pub(crate) use media::push_preview_parts;
#[cfg(not(target_family = "wasm"))]
pub(crate) use pusher::GATEWAY_PATH;
pub(crate) use pusher::{gateway, pusher_display_name};
pub use pusher::{remove_pusher, set_email_pusher, set_pusher};
pub use view::{
    every_encrypted_event_pushed, fetch_push_event, is_backfill, is_read, notification, notifies,
    uses_direct_push_rules,
};
pub(crate) use view::{
    foreground_notification, invite_notification, is_alertable_kind, raw_is_encrypted,
};

#[cfg(test)]
mod tests;
