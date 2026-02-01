//! Data models for facilities and contaminants.
//!
//! These types mirror the MongoDB schema and support serialization to/from BSON.
//! All fields are optional to handle incomplete data from various sources.
//! Contaminants reference facilities via [`Contaminant::facility__uid`].

mod facility;
mod contaminant;

pub use facility::Facility;
pub use contaminant::Contaminant;
