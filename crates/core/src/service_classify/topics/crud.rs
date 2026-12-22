//! Listing, adding, renaming and deleting topics.
use super::*;

impl Service {
    pub fn topics(&self) -> Result<Vec<TopicDto>, ErrorDto> {
        let store = self.store()?;
        topics_of(&store)
    }

    pub fn add_topic(&self, name: &str, parent_id: Option<i64>, keywords: &[String]) -> Result<TopicDto, ErrorDto> {
        let name = clean_name(name)?;
        let store = self.store()?;
        if let Some(p) = parent_id {
            exists(&store, p)?;
        }
        check_unique(&store, &name, parent_id, None)?;
        let pos: i64 = store
            .conn()
            .query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM topics WHERE COALESCE(parent_id, 0) = COALESCE(?1, 0)",
                [parent_id],
                |r| r.get(0),
            )
            .map_err(sqlite_err)?;
        store
            .conn()
            .execute(
                "INSERT INTO topics (name, parent_id, keywords, position) VALUES (?1, ?2, ?3, ?4)",
                params![name, parent_id, keywords.join(","), pos],
            )
            .map_err(sqlite_err)?;
        let id = store.conn().last_insert_rowid();
        topics_of(&store)?
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(unknown_topic)
    }

    pub fn rename_topic(&self, id: i64, name: &str) -> Result<(), ErrorDto> {
        let name = clean_name(name)?;
        let store = self.store()?;
        let parent: Option<i64> = store
            .conn()
            .query_row("SELECT parent_id FROM topics WHERE id = ?1", [id], |r| r.get(0))
            .optional()
            .map_err(sqlite_err)?
            .ok_or_else(unknown_topic)?;
        check_unique(&store, &name, parent, Some(id))?;
        store
            .conn()
            .execute("UPDATE topics SET name = ?1 WHERE id = ?2", params![name, id])
            .map_err(sqlite_err)?;
        Ok(())
    }

    pub fn set_topic_keywords(&self, id: i64, keywords: &[String]) -> Result<(), ErrorDto> {
        let store = self.store()?;
        exists(&store, id)?;
        let kws: Vec<String> = keywords
            .iter()
            .map(|k| k.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|k| !k.is_empty())
            .collect();
        store
            .conn()
            .execute(
                "UPDATE topics SET keywords = ?1 WHERE id = ?2",
                params![kws.join(","), id],
            )
            .map_err(sqlite_err)?;
        Ok(())
    }

    /// Deletes a topic with its assignments and learned rules; refused while it has sub-topics.
    pub fn delete_topic(&self, id: i64) -> Result<(), ErrorDto> {
        let store = self.store()?;
        exists(&store, id)?;
        let kids: i64 = store
            .conn()
            .query_row("SELECT COUNT(*) FROM topics WHERE parent_id = ?1", [id], |r| r.get(0))
            .map_err(sqlite_err)?;
        if kids > 0 {
            return Err(err(
                "topic_has_children",
                "Chủ đề còn chủ đề con: hãy xóa hoặc chuyển chủ đề con trước.",
            ));
        }
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        tx.execute(
            "DELETE FROM file_tags WHERE file_id IN (SELECT file_id FROM assignments WHERE topic_id = ?1)",
            [id],
        )
        .map_err(sqlite_err)?;
        tx.execute("DELETE FROM topics WHERE id = ?1", [id])
            .map_err(sqlite_err)?;
        tx.commit().map_err(sqlite_err)?;
        Ok(())
    }
}
