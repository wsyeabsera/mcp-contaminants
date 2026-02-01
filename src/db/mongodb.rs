use anyhow::{Context, Result};
use mongodb::bson::doc;
use mongodb::options::FindOptions;
use mongodb::{Client, Collection, Database};

use crate::models::{Contaminant, Facility};

const FACILITIES_COLLECTION: &str = "facilities";
const CONTAMINANTS_COLLECTION: &str = "contaminants";
const DEFAULT_LIMIT: i64 = 100;

/// MongoDB repository for Facility and Contaminant read-only operations.
#[derive(Clone)]
pub struct MongoRepo {
    db: Database,
}

impl MongoRepo {
    /// Create a new repository connected to the given MongoDB URI and database name.
    pub async fn new(uri: &str, database: &str) -> Result<Self> {
        let client = Client::with_uri_str(uri)
            .await
            .context("Failed to connect to MongoDB")?;
        let db = client.database(database);
        Ok(Self { db })
    }

    fn facilities(&self) -> Collection<mongodb::bson::Document> {
        self.db.collection(FACILITIES_COLLECTION)
    }

    fn contaminants(&self) -> Collection<mongodb::bson::Document> {
        self.db.collection(CONTAMINANTS_COLLECTION)
    }

    /// List all facilities with an optional limit.
    pub async fn list_facilities(&self, limit: Option<i64>) -> Result<Vec<Facility>> {
        let limit = limit.unwrap_or(DEFAULT_LIMIT);
        let opts = FindOptions::builder().limit(limit).build();
        let mut cursor = self
            .facilities()
            .find(doc! {}, opts)
            .await
            .context("Failed to list facilities")?;
        let mut out = Vec::new();
        while cursor.advance().await.context("Cursor advance failed")? {
            let doc = cursor.deserialize_current().context("Deserialize facility")?;
            let facility = Facility::from_document(&doc).context("Parse facility")?;
            out.push(facility);
        }
        Ok(out)
    }

    /// Get a single facility by UID.
    pub async fn get_facility(&self, uid: &str) -> Result<Option<Facility>> {
        let filter = doc! { "facility__uid": uid };
        let opt = self
            .facilities()
            .find_one(filter, None)
            .await
            .context("Failed to get facility")?;
        let Some(doc) = opt else {
            return Ok(None);
        };
        let facility = Facility::from_document(&doc).context("Parse facility")?;
        Ok(Some(facility))
    }

    /// List all contaminants with optional limit and optional facility filter.
    pub async fn list_contaminants(
        &self,
        limit: Option<i64>,
        facility_uid: Option<&str>,
    ) -> Result<Vec<Contaminant>> {
        let limit = limit.unwrap_or(DEFAULT_LIMIT);
        let filter = if let Some(uid) = facility_uid {
            doc! { "facility__uid": uid }
        } else {
            doc! {}
        };
        let opts = FindOptions::builder().limit(limit).build();
        let mut cursor = self
            .contaminants()
            .find(filter, opts)
            .await
            .context("Failed to list contaminants")?;
        let mut out = Vec::new();
        while cursor.advance().await.context("Cursor advance failed")? {
            let doc = cursor.deserialize_current().context("Deserialize contaminant")?;
            let contaminant = Contaminant::from_document(&doc).context("Parse contaminant")?;
            out.push(contaminant);
        }
        Ok(out)
    }

    /// Get a single contaminant by UID.
    pub async fn get_contaminant(&self, uid: &str) -> Result<Option<Contaminant>> {
        let filter = doc! { "contaminant__uid": uid };
        let opt = self
            .contaminants()
            .find_one(filter, None)
            .await
            .context("Failed to get contaminant")?;
        let Some(doc) = opt else {
            return Ok(None);
        };
        let contaminant = Contaminant::from_document(&doc).context("Parse contaminant")?;
        Ok(Some(contaminant))
    }

    /// List contaminants for a specific facility.
    pub async fn list_contaminants_by_facility(
        &self,
        facility_uid: &str,
        limit: Option<i64>,
    ) -> Result<Vec<Contaminant>> {
        self.list_contaminants(limit, Some(facility_uid))
            .await
    }
}
