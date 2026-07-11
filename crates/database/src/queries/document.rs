use crate::{
    Database,
    errors::DatabaseError,
    models::document::{DOCUMENT_AWAITING_UPLOAD, DOCUMENT_QUEUED, Document, DocumentStatus},
};

impl Database {
    pub async fn create_document_upload(
        &self,
        owner_id: i64,
        name: &str,
        object_key: &str,
        content_type: &str,
        size_bytes: i64,
    ) -> Result<Document, DatabaseError> {
        let result = sqlx::query(
            "INSERT INTO documents (owner_id, name, object_key, content_type, size_bytes, status) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(owner_id)
        .bind(name)
        .bind(object_key)
        .bind(content_type)
        .bind(size_bytes)
        .bind(DOCUMENT_AWAITING_UPLOAD)
        .execute(&self.pool)
        .await?;

        self.query_document_by_id(result.last_insert_rowid()).await
    }

    pub async fn query_document_by_id(&self, id: i64) -> Result<Document, DatabaseError> {
        sqlx::query_as(
            "SELECT id, owner_id, name, object_key, content_type, size_bytes, status, created_at, updated_at FROM documents WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_document_not_found)
    }

    pub async fn query_documents_for_owner(
        &self,
        owner_id: i64,
    ) -> Result<Vec<Document>, DatabaseError> {
        Ok(sqlx::query_as(
            "SELECT id, owner_id, name, object_key, content_type, size_bytes, status, created_at, updated_at FROM documents WHERE owner_id = ? ORDER BY created_at DESC, id DESC",
        )
        .bind(owner_id)
        .fetch_all(&self.pool)
        .await?)
    }

    pub async fn queue_document_processing(
        &self,
        id: i64,
    ) -> Result<DocumentStatus, DatabaseError> {
        let mut transaction = self.pool.begin().await?;
        let result = sqlx::query(
            "UPDATE documents SET status = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND status = ?",
        )
        .bind(DOCUMENT_QUEUED)
        .bind(id)
        .bind(DOCUMENT_AWAITING_UPLOAD)
        .execute(&mut *transaction)
        .await?;

        if result.rows_affected() == 0 {
            let exists =
                sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM documents WHERE id = ?")
                    .bind(id)
                    .fetch_one(&mut *transaction)
                    .await?;
            return if exists == 0 {
                Err(DatabaseError::DocumentNotFound)
            } else {
                Err(DatabaseError::InvalidDocumentState)
            };
        }

        sqlx::query(
            "INSERT INTO document_jobs (document_id, task_type, status) VALUES (?, 'process_document', 'queued')",
        )
        .bind(id)
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;

        self.query_document_status(id).await
    }

    pub async fn query_document_status(&self, id: i64) -> Result<DocumentStatus, DatabaseError> {
        sqlx::query_as(
            r#"
            SELECT d.id, d.status, j.status AS job_status, d.updated_at
            FROM documents d
            LEFT JOIN document_jobs j ON j.document_id = d.id
            WHERE d.id = ?
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_document_not_found)
    }
}

fn map_document_not_found(error: sqlx::Error) -> DatabaseError {
    match error {
        sqlx::Error::RowNotFound => DatabaseError::DocumentNotFound,
        error => DatabaseError::Sqlx(error),
    }
}
