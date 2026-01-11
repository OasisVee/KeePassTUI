use anyhow::{Context, Result};
use keepass::{Database, DatabaseKey};
use std::fs::File;
use std::path::Path;
use zeroize::Zeroize;

pub struct DbHandler {
    pub db: Database,
    pub path: String,
    pub key: DatabaseKey,
}

impl DbHandler {
    pub fn open<P: AsRef<Path>>(
        path: P,
        password: Option<String>,
        keyfile_path: Option<P>,
    ) -> Result<Self> {
        let mut database_key = DatabaseKey::new();

        if let Some(mut pw) = password {
            database_key = database_key.with_password(&pw);
            pw.zeroize();
        }

        if let Some(kf_path) = keyfile_path {
            let mut kf = File::open(kf_path).context("Failed to open keyfile")?;
            database_key = database_key.with_keyfile(&mut kf).context("Failed to read keyfile")?;
        }

        let path_str = path.as_ref().to_string_lossy().into_owned();
        let mut db_file = File::open(&path).context("Failed to open database file")?;
        let db = Database::open(&mut db_file, database_key.clone())
            .context("Failed to decrypt database. Check your password and keyfile.")?;

        Ok(Self {
            db,
            path: path_str,
            key: database_key,
        })
    }

    pub fn save(&mut self) -> Result<()> {
        let mut db_file = File::create(&self.path).context("Failed to create database file for saving")?;
        self.db.save(&mut db_file, self.key.clone()).context("Failed to save database")?;
        Ok(())
    }
}
