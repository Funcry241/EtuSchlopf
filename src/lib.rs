#![forbid(unsafe_code)]

/// Pure finite reading-course model shared by the owner adapter and callers.
/// It contains no material identity, parser, writer, or adoption capability.
#[path = "pipeline_shards/joint_reading_c3_course.rs"]
pub mod joint_reading_course;

pub mod console_presentation_contract;
pub mod console_status_record;
pub mod corpus_run_manifest;
#[path = "build_gate/formal_green_contract.rs"]
pub mod formal_green_contract;

pub mod observation;

pub mod observation_protocol;

pub mod observation_snapshot_projection;

pub mod observation_protocol_encoder;

pub mod observation_transport;

pub mod observation_receiver;

pub mod observation_session_aggregator;

// Gemeinsame Schnittstelle für Quelle, Zeichen, Seitenplanung und Druck.
#[cfg(test)]
#[path = "satz_beispiel.rs"]
pub mod beispiel;
#[path = "satz_vertrag.rs"]
pub mod vertrag;
#[path = "satz_z1.rs"]
pub mod z1;
#[path = "satz_z2.rs"]
pub mod z2;
#[path = "satz_z3.rs"]
pub mod z3;
#[path = "satz_z4.rs"]
pub mod z4;
#[path = "satz_z5.rs"]
pub mod z5;
#[path = "satz_z5_gesamt.rs"]
pub mod z5_gesamt;
#[path = "satz_z6.rs"]
pub mod z6;

#[path = "satz_druck.rs"]
pub mod satz_druck;
