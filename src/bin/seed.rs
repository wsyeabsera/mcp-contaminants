//! Seed script to populate MongoDB with sample Facility and Contaminant data.
//!
//! Inserts three sample facilities and three sample contaminants so the MCP server
//! can be tried without importing real data. Requires MongoDB to be running.
//!
//! # Usage
//!
//! ```text
//! cargo run --bin seed
//! cargo run --bin seed -- --clear   # or -c
//! ```
//!
//! # Options
//!
//! - **`--clear`** / **`-c`** — Drop the `facilities` and `contaminants` collections
//!   before inserting. Use for a fresh seed; without it, new documents are appended
//!   and duplicates may appear.
//!
//! # Environment
//!
//! Uses `MONGODB_URI` (default: `mongodb://localhost:27017`) and `MONGODB_DATABASE`
//! (default: `mcp_contaminants`) from the environment or `.env` file.
//!
//! # Examples
//!
//! Seed with existing data kept:
//!
//! ```text
//! cargo run --bin seed
//! ```
//!
//! Reset and seed from scratch:
//!
//! ```text
//! cargo run --bin seed -- --clear
//! ```

use anyhow::Result;
use chrono::Utc;
use mongodb::options::{DropCollectionOptions, InsertManyOptions};
use mongodb::{Client, Collection};

use mcp_contaminants::{Contaminant, Facility};

const FACILITIES_COLLECTION: &str = "facilities";
const CONTAMINANTS_COLLECTION: &str = "contaminants";

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt::init();

    let clear = std::env::args().any(|a| a == "--clear" || a == "-c");
    let uri = std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let database = std::env::var("MONGODB_DATABASE").unwrap_or_else(|_| "mcp_contaminants".to_string());

    tracing::info!("Connecting to MongoDB at {} database {}", uri, database);
    let client = Client::with_uri_str(&uri).await?;
    let db = client.database(&database);

    if clear {
        tracing::info!("Dropping collections (--clear)");
        let opts = DropCollectionOptions::builder().build();
        db.collection::<mongodb::bson::Document>(FACILITIES_COLLECTION)
            .drop(opts.clone())
            .await
            .ok();
        db.collection::<mongodb::bson::Document>(CONTAMINANTS_COLLECTION)
            .drop(opts)
            .await
            .ok();
    }

    let facilities = sample_facilities();
    let facility_uids: Vec<String> = facilities
        .iter()
        .filter_map(|f| f.facility__uid.clone())
        .collect();

    let contaminants = sample_contaminants(&facility_uids);

    insert_facilities(&db, &facilities).await?;
    insert_contaminants(&db, &contaminants).await?;

    tracing::info!(
        "Seeded {} facilities and {} contaminants",
        facilities.len(),
        contaminants.len()
    );
    Ok(())
}

fn sample_facilities() -> Vec<Facility> {
    let now = Utc::now().to_rfc3339();
    vec![
        Facility {
            facility__uid: Some("fac-001".to_string()),
            facility__name: Some("North Valley Waste Facility".to_string()),
            facility__nickname: Some("North Valley".to_string()),
            facility__sort_code: Some("NV01".to_string()),
            facility__phone: Some("+1-555-100-2000".to_string()),
            facility__email: Some("contact@northvalley.example".to_string()),
            facility__address: Some("100 Industrial Blvd".to_string()),
            facility__city: Some("Springfield".to_string()),
            facility__postal_code: Some("12345".to_string()),
            facility__country: Some("USA".to_string()),
            facility__door_count: Some(12),
            facility__number_of_doors: Some(12),
            facility__created_at: Some(now.clone()),
            facility__updated_at: Some(now.clone()),
            ..Default::default()
        },
        Facility {
            facility__uid: Some("fac-002".to_string()),
            facility__name: Some("South Gate Recycling Center".to_string()),
            facility__nickname: Some("South Gate".to_string()),
            facility__sort_code: Some("SG02".to_string()),
            facility__phone: Some("+1-555-200-3000".to_string()),
            facility__email: Some("info@southgate.example".to_string()),
            facility__address: Some("200 Green Way".to_string()),
            facility__city: Some("Riverside".to_string()),
            facility__postal_code: Some("67890".to_string()),
            facility__country: Some("USA".to_string()),
            facility__door_count: Some(8),
            facility__number_of_doors: Some(8),
            facility__created_at: Some(now.clone()),
            facility__updated_at: Some(now.clone()),
            ..Default::default()
        },
        Facility {
            facility__uid: Some("fac-003".to_string()),
            facility__name: Some("Central Transfer Station".to_string()),
            facility__nickname: Some("Central".to_string()),
            facility__sort_code: Some("CT03".to_string()),
            facility__address: Some("500 Transfer Rd".to_string()),
            facility__city: Some("Metro City".to_string()),
            facility__postal_code: Some("10101".to_string()),
            facility__country: Some("USA".to_string()),
            facility__door_count: Some(20),
            facility__number_of_doors: Some(20),
            facility__created_at: Some(now.clone()),
            facility__updated_at: Some(now.clone()),
            ..Default::default()
        },
    ]
}

fn sample_contaminants(facility_uids: &[String]) -> Vec<Contaminant> {
    let now = Utc::now().to_rfc3339();
    let fac1 = facility_uids.first().cloned().unwrap_or_else(|| "fac-001".to_string());
    let fac2 = facility_uids.get(1).cloned().unwrap_or_else(|| "fac-002".to_string());

    vec![
        Contaminant {
            contaminant__uid: Some("cont-001".to_string()),
            facility__uid: Some(fac1.clone()),
            facility__name: Some("North Valley Waste Facility".to_string()),
            facility__sort_code: Some("NV01".to_string()),
            contaminant__reason: Some("Plastic bag in paper stream".to_string()),
            contaminant__notes: Some("Single use bag".to_string()),
            wasteitem__friendly_name: Some("Plastic bag".to_string()),
            analysis__material: Some("Plastic".to_string()),
            analysis__estimated_size: Some("Medium".to_string()),
            bunker__gate_number: Some("3".to_string()),
            shipment__license_plate: Some("ABC-1234".to_string()),
            contaminant__created_at: Some(now.clone()),
            contaminant__updated_at: Some(now.clone()),
            ..Default::default()
        },
        Contaminant {
            contaminant__uid: Some("cont-002".to_string()),
            facility__uid: Some(fac1.clone()),
            facility__name: Some("North Valley Waste Facility".to_string()),
            facility__sort_code: Some("NV01".to_string()),
            contaminant__reason: Some("Metal can in organic".to_string()),
            wasteitem__friendly_name: Some("Aluminum can".to_string()),
            analysis__material: Some("Metal".to_string()),
            analysis__estimated_size: Some("Small".to_string()),
            bunker__gate_number: Some("1".to_string()),
            contaminant__created_at: Some(now.clone()),
            contaminant__updated_at: Some(now.clone()),
            ..Default::default()
        },
        Contaminant {
            contaminant__uid: Some("cont-003".to_string()),
            facility__uid: Some(fac2.clone()),
            facility__name: Some("South Gate Recycling Center".to_string()),
            facility__sort_code: Some("SG02".to_string()),
            contaminant__reason: Some("Styrofoam in cardboard".to_string()),
            wasteitem__friendly_name: Some("Styrofoam".to_string()),
            analysis__material: Some("Foam".to_string()),
            analysis__estimated_size: Some("Large".to_string()),
            bunker__gate_number: Some("5".to_string()),
            contaminant__created_at: Some(now.clone()),
            contaminant__updated_at: Some(now.clone()),
            ..Default::default()
        },
    ]
}

async fn insert_facilities(
    db: &mongodb::Database,
    facilities: &[Facility],
) -> Result<()> {
    let coll: Collection<mongodb::bson::Document> = db.collection(FACILITIES_COLLECTION);
    let docs: Vec<mongodb::bson::Document> = facilities
        .iter()
        .map(|f| f.to_document())
        .collect::<Result<Vec<_>, _>>()?;
    if docs.is_empty() {
        return Ok(());
    }
    coll.insert_many(docs, InsertManyOptions::builder().build())
        .await?;
    Ok(())
}

async fn insert_contaminants(
    db: &mongodb::Database,
    contaminants: &[Contaminant],
) -> Result<()> {
    let coll: Collection<mongodb::bson::Document> = db.collection(CONTAMINANTS_COLLECTION);
    let docs: Vec<mongodb::bson::Document> = contaminants
        .iter()
        .map(|c| c.to_document())
        .collect::<Result<Vec<_>, _>>()?;
    if docs.is_empty() {
        return Ok(());
    }
    coll.insert_many(docs, InsertManyOptions::builder().build())
        .await?;
    Ok(())
}
