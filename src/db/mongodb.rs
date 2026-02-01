//! MongoDB repository implementation.
//!
//! Provides read-only access to the `facilities` and `contaminants` collections
//! via [`MongoRepo`]. All queries use a default limit when none is specified.

use anyhow::{Context, Result};
use mongodb::bson::doc;
use mongodb::options::FindOptions;
use mongodb::{Client, Collection, Database};

use crate::models::{Contaminant, Facility};

const FACILITIES_COLLECTION: &str = "facilities";
const CONTAMINANTS_COLLECTION: &str = "contaminants";
const DEFAULT_LIMIT: i64 = 100;

/// MongoDB repository for facility and contaminant read-only operations.
///
/// Uses the repository pattern: one instance per database, with methods for
/// listing and fetching facilities and contaminants. Default limit for list
/// operations is 100 documents.
///
/// # Examples
///
/// ```no_run
/// use mcp_contaminants::MongoRepo;
///
/// # async fn example() -> anyhow::Result<()> {
/// let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
/// let facilities = repo.list_facilities(Some(10)).await?;
/// let facility = repo.get_facility("fac-001").await?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct MongoRepo {
    db: Database,
}

impl MongoRepo {
    /// Creates a new repository connected to the given MongoDB URI and database name.
    ///
    /// # Arguments
    ///
    /// * `uri` - MongoDB connection string (e.g. `mongodb://localhost:27017`).
    /// * `database` - Database name (e.g. `mcp_contaminants`).
    ///
    /// # Returns
    ///
    /// Returns `Ok(MongoRepo)` on successful connection.
    ///
    /// # Errors
    ///
    /// Returns an error if the connection to MongoDB fails (e.g. invalid URI or
    /// server unreachable).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcp_contaminants::MongoRepo;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
    /// # Ok(())
    /// # }
    /// ```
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

    /// Lists all facilities with an optional limit.
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum number of facilities to return. If `None`, uses the
    ///   default limit (100).
    ///
    /// # Returns
    ///
    /// Returns a vector of [`Facility`] instances, possibly empty.
    ///
    /// # Errors
    ///
    /// Returns an error if the MongoDB query fails or document deserialization fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcp_contaminants::MongoRepo;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
    /// let facilities = repo.list_facilities(Some(50)).await?;
    /// # Ok(())
    /// # }
    /// ```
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

    /// Gets a single facility by UID.
    ///
    /// # Arguments
    ///
    /// * `uid` - The facility unique identifier (e.g. `fac-001`).
    ///
    /// # Returns
    ///
    /// Returns `Ok(Some(Facility))` if found, `Ok(None)` if no document matches.
    ///
    /// # Errors
    ///
    /// Returns an error if the MongoDB query fails or document deserialization fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcp_contaminants::MongoRepo;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
    /// let facility = repo.get_facility("fac-001").await?;
    /// # Ok(())
    /// # }
    /// ```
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

    /// Lists all contaminants with optional limit and optional facility filter.
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum number of contaminants to return. If `None`, uses the
    ///   default limit (100).
    /// * `facility_uid` - If `Some(uid)`, only contaminants for that facility are
    ///   returned; if `None`, all contaminants are returned.
    ///
    /// # Returns
    ///
    /// Returns a vector of [`Contaminant`] instances, possibly empty.
    ///
    /// # Errors
    ///
    /// Returns an error if the MongoDB query fails or document deserialization fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcp_contaminants::MongoRepo;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
    /// let all = repo.list_contaminants(Some(20), None).await?;
    /// let at_facility = repo.list_contaminants(Some(10), Some("fac-001")).await?;
    /// # Ok(())
    /// # }
    /// ```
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

    /// Gets a single contaminant by UID.
    ///
    /// # Arguments
    ///
    /// * `uid` - The contaminant unique identifier (e.g. `cont-001`).
    ///
    /// # Returns
    ///
    /// Returns `Ok(Some(Contaminant))` if found, `Ok(None)` if no document matches.
    ///
    /// # Errors
    ///
    /// Returns an error if the MongoDB query fails or document deserialization fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcp_contaminants::MongoRepo;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let repo = MongoRepo::new("mongodb://localhost:27017", "mcp_contaminants").await?;
    /// let contaminant = repo.get_contaminant("cont-001").await?;
    /// # Ok(())
    /// # }
    /// ```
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

    /// Lists contaminants for a specific facility.
    ///
    /// Equivalent to [`list_contaminants`](Self::list_contaminants) with
    /// `facility_uid: Some(facility_uid)`.
    ///
    /// # Arguments
    ///
    /// * `facility_uid` - The facility unique identifier.
    /// * `limit` - Maximum number of contaminants to return. If `None`, uses the
    ///   default limit (100).
    ///
    /// # Returns
    ///
    /// Returns a vector of [`Contaminant`] instances for the given facility.
    ///
    /// # Errors
    ///
    /// Returns an error if the MongoDB query fails or document deserialization fails.
    pub async fn list_contaminants_by_facility(
        &self,
        facility_uid: &str,
        limit: Option<i64>,
    ) -> Result<Vec<Contaminant>> {
        self.list_contaminants(limit, Some(facility_uid))
            .await
    }
}
