#![allow(dead_code)]

// Apron Defaults:
pub(crate) const APRON_VERSION:                    u64     = 11;
pub(crate) const APRON_SUPPORTED_SIGNUP:           &[&str] = &["guest"];
pub(crate) const APRON_SUPPORTED_AUTH:             &[&str] = &["token"];
pub(crate) const DEFAULT_APRON_CAPABILITIES:       &[&str] = &["edit","history"];
pub(crate) const DEFAULT_APRON_MAX_HISTORY:        u64     = 10000;
pub(crate) const DEFAULT_APRON_SERVER_TITLE:       &str    = "Gingersnaps";
pub(crate) const DEFAULT_APRON_SERVER_DESCRIPTION: &str    = "A Gingersnaps Server";
pub(crate) const DEFAULT_APRON_SERVER_WELCOME:     &str    = "Welcome to the server!";
pub(crate) const DEFAULT_APRON_ROOM:               &str    = "default";
pub(crate) const DEFAULT_APRON_ROOM_TITLE:         &str    = "Den";
pub(crate) const DEFAULT_APRON_ROOM_DESCRIPTION:   &str    = "Where the pack gathers.";
pub(crate) const DEFAULT_APRON_LOG_DIR:            &str    = "apron_log";
