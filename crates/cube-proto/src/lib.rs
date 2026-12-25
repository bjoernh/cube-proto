//! Wire-protocol types for the cubed control plane.
//!
//! See the for the normative definitions.
//!
//! This crate intentionally has no I/O surface — only types and their
//! serde implementations. Transport (Unix `SOCK_SEQPACKET`, framing,
//! `SCM_RIGHTS`) lives in the daemon and client crates that consume these
//! types.

pub mod doctor;
pub mod error;
pub mod event;
pub mod frame_header;
pub mod handshake_datagram;
pub mod input;
pub mod request;
pub mod response;
pub mod session_token;
pub mod status;
pub mod subscription;
pub mod value;

pub use doctor::{CheckLevel, CheckResult, DoctorReportPayload};
pub use error::{CubeErrno, CubeError};
pub use event::{
    ChangeSource, Event, FocusLostReason, OverlayDismissReason, PowerState, PresentDroppedReason,
    ReleaseReason, SubscriptionEndReason,
};
pub use handshake_datagram::{HANDSHAKE_BYTES, HANDSHAKE_MAGIC, HandshakeDatagram, HandshakeError};
pub use input::{BindingScope, ControllerInfo, ControllerProfile};
pub use request::{
    Capabilities, HelloResult, OverlayInputMode, Request, TransitionKind, TransitionSpec,
};
pub use response::{Response, ResponseBody};
pub use status::{
    BatteryCellStatus, BatteryDetailStatus, BatteryHealth, BatteryState, BatteryStatus,
    CompositorStatus, CubedStatus, DisplayStatus, FramesDropped, OverlayStatus, PauseCauses,
    PerAppStatus, StatusReport,
};
pub use subscription::{
    BrightnessSnapshot, HeldButton, InputBindingsSnapshot, InputCaptureSnapshot, LifecycleSnapshot,
    PowerSnapshot, SessionSnapshot, Snapshot, SubscribeResult, TelemetrySnapshot,
};
pub use value::{Color, Damage, Format, ParamValue, Vec2, Vec3};

/// Maximum permitted wire-message size.
pub const MAX_MESSAGE_BYTES: usize = 65_536;

/// Control-protocol major version (`hello`/`EVERSION` gate).
///
/// `EVERSION` rejects a `hello` whose major component differs from this
/// value. v6 is a **minor** bump within major 1: v5/`libcube`
/// clients sending `hello {protocol_version: "1.0"}` (or any `"1.x"`)
/// remain compatible and need no changes.
pub const PROTOCOL_MAJOR: u32 = 1;

/// Control-protocol minor version.
///
/// Minor `1` marked the addition of `focus.lost`, `focus.gained`,
/// `power.blank`, `power.wake`, and the residency model. Minor `2` marks the
/// event-subscription surface (the extended `subscribe`/
/// `unsubscribe`, the `subscriptions` verb, the new event payloads, and the
/// `SubscribeResult`/`Snapshot` response model). Minor `3` adds the battery
/// (`status`, the `power` snapshot section and the `power.battery` event).
///
/// Minors are additive. A client detects a surface by reading `cubed`'s
/// advertised [`PROTOCOL_VERSION`] from the `hello` OK response
/// ([`HelloResult`]) and checking the minor against the one that introduced what
/// it needs, not against this constant, which moves on with every addition.
pub const PROTOCOL_MINOR: u32 = 3;

/// Full protocol version string advertised by `cubed` in the `hello` OK
/// response (`"<major>.<minor>"`). Not to be confused with the app/manifest
/// `version` field (semver `"2.0.0"` in the worked example) — that
/// is an unrelated per-app version, not the control-protocol version.
pub const PROTOCOL_VERSION: &str = "1.3";

/// Expected payload size for a single remote frame.
pub const REMOTE_FRAME_PAYLOAD_BYTES: usize = 49_152;

/// Errors returned by this crate's utility helpers.
#[derive(Debug, thiserror::Error)]
pub enum ProtoError {
    #[error("message exceeds MAX_MESSAGE_BYTES ({MAX_MESSAGE_BYTES}): {len} bytes")]
    Oversize { len: usize },
}

/// Return `Err(ProtoError::Oversize)` if `bytes` exceeds `MAX_MESSAGE_BYTES`.
///
/// Messages exactly at the limit are accepted.
pub fn enforce_max_size(bytes: &[u8]) -> Result<(), ProtoError> {
    if bytes.len() > MAX_MESSAGE_BYTES {
        Err(ProtoError::Oversize { len: bytes.len() })
    } else {
        Ok(())
    }
}
