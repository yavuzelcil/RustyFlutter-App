use rusqlite::{params, Connection, Result as SqlResult};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use std::sync::{Arc, Mutex};

use crate::models::{Appointment, AppointmentStatus};

/// Veritabanı yöneticisi
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Yeni veritabanı bağlantısı oluştur
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)
            .context("Veritabanı bağlantısı oluşturulamadı")?;
        
        let db = Database {
            conn: Arc::new(Mutex::new(conn)),
        };

        db.init_tables()?;
        Ok(db)
    }

    /// Tabloları oluştur
    fn init_tables(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS appointments (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                description TEXT NOT NULL,
                date_time TEXT NOT NULL,
                customer_name TEXT NOT NULL,
                customer_phone TEXT,
                customer_email TEXT,
                status TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT
            )",
            [],
        )?;

        // Index'ler oluştur
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_date_time ON appointments(date_time)",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_status ON appointments(status)",
            [],
        )?;

        Ok(())
    }

    /// Randevu oluştur
    pub fn create_appointment(&self, appointment: &Appointment) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        
        conn.execute(
            "INSERT INTO appointments (
                id, title, description, date_time, customer_name,
                customer_phone, customer_email, status, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                appointment.id,
                appointment.title,
                appointment.description,
                appointment.date_time.to_rfc3339(),
                appointment.customer_name,
                appointment.customer_phone,
                appointment.customer_email,
                appointment.status.as_str(),
                appointment.created_at.to_rfc3339(),
                appointment.updated_at.map(|dt| dt.to_rfc3339()),
            ],
        )?;

        Ok(())
    }

    /// Tüm randevuları getir
    pub fn get_all_appointments(&self) -> Result<Vec<Appointment>> {
        let conn = self.conn.lock().unwrap();
        
        let mut stmt = conn.prepare(
            "SELECT id, title, description, date_time, customer_name,
                    customer_phone, customer_email, status, created_at, updated_at
             FROM appointments
             ORDER BY date_time DESC"
        )?;

        let appointments = stmt.query_map([], |row| {
            Ok(Appointment {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                date_time: row.get::<_, String>(3)?.parse::<DateTime<Utc>>().unwrap(),
                customer_name: row.get(4)?,
                customer_phone: row.get(5)?,
                customer_email: row.get(6)?,
                status: AppointmentStatus::from_str(&row.get::<_, String>(7)?)
                    .unwrap_or(AppointmentStatus::Scheduled),
                created_at: row.get::<_, String>(8)?.parse::<DateTime<Utc>>().unwrap(),
                updated_at: row.get::<_, Option<String>>(9)?
                    .and_then(|s| s.parse::<DateTime<Utc>>().ok()),
            })
        })?
        .collect::<SqlResult<Vec<_>>>()?;

        Ok(appointments)
    }

    /// ID'ye göre randevu getir
    pub fn get_appointment_by_id(&self, id: &str) -> Result<Option<Appointment>> {
        let conn = self.conn.lock().unwrap();
        
        let mut stmt = conn.prepare(
            "SELECT id, title, description, date_time, customer_name,
                    customer_phone, customer_email, status, created_at, updated_at
             FROM appointments
             WHERE id = ?1"
        )?;

        let result = stmt.query_row(params![id], |row| {
            Ok(Appointment {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                date_time: row.get::<_, String>(3)?.parse::<DateTime<Utc>>().unwrap(),
                customer_name: row.get(4)?,
                customer_phone: row.get(5)?,
                customer_email: row.get(6)?,
                status: AppointmentStatus::from_str(&row.get::<_, String>(7)?)
                    .unwrap_or(AppointmentStatus::Scheduled),
                created_at: row.get::<_, String>(8)?.parse::<DateTime<Utc>>().unwrap(),
                updated_at: row.get::<_, Option<String>>(9)?
                    .and_then(|s| s.parse::<DateTime<Utc>>().ok()),
            })
        });

        match result {
            Ok(appointment) => Ok(Some(appointment)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Randevu güncelle
    pub fn update_appointment(&self, appointment: &Appointment) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        
        conn.execute(
            "UPDATE appointments
             SET title = ?1, description = ?2, date_time = ?3, customer_name = ?4,
                 customer_phone = ?5, customer_email = ?6, status = ?7, updated_at = ?8
             WHERE id = ?9",
            params![
                appointment.title,
                appointment.description,
                appointment.date_time.to_rfc3339(),
                appointment.customer_name,
                appointment.customer_phone,
                appointment.customer_email,
                appointment.status.as_str(),
                Utc::now().to_rfc3339(),
                appointment.id,
            ],
        )?;

        Ok(())
    }

    /// Randevu sil
    pub fn delete_appointment(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM appointments WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Tarihe göre randevuları getir
    pub fn get_appointments_by_date(&self, date: DateTime<Utc>) -> Result<Vec<Appointment>> {
        let conn = self.conn.lock().unwrap();
        
        let start = date.date_naive().and_hms_opt(0, 0, 0).unwrap();
        let end = date.date_naive().and_hms_opt(23, 59, 59).unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, title, description, date_time, customer_name,
                    customer_phone, customer_email, status, created_at, updated_at
             FROM appointments
             WHERE date_time >= ?1 AND date_time <= ?2
             ORDER BY date_time ASC"
        )?;

        let appointments = stmt.query_map(
            params![start.to_string(), end.to_string()],
            |row| {
                Ok(Appointment {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    date_time: row.get::<_, String>(3)?.parse::<DateTime<Utc>>().unwrap(),
                    customer_name: row.get(4)?,
                    customer_phone: row.get(5)?,
                    customer_email: row.get(6)?,
                    status: AppointmentStatus::from_str(&row.get::<_, String>(7)?)
                        .unwrap_or(AppointmentStatus::Scheduled),
                    created_at: row.get::<_, String>(8)?.parse::<DateTime<Utc>>().unwrap(),
                    updated_at: row.get::<_, Option<String>>(9)?
                        .and_then(|s| s.parse::<DateTime<Utc>>().ok()),
                })
            }
        )?
        .collect::<SqlResult<Vec<_>>>()?;

        Ok(appointments)
    }

    /// Gelecek randevuları getir
    pub fn get_upcoming_appointments(&self) -> Result<Vec<Appointment>> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now();
        
        let mut stmt = conn.prepare(
            "SELECT id, title, description, date_time, customer_name,
                    customer_phone, customer_email, status, created_at, updated_at
             FROM appointments
             WHERE date_time >= ?1
             ORDER BY date_time ASC"
        )?;

        let appointments = stmt.query_map(params![now.to_rfc3339()], |row| {
            Ok(Appointment {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                date_time: row.get::<_, String>(3)?.parse::<DateTime<Utc>>().unwrap(),
                customer_name: row.get(4)?,
                customer_phone: row.get(5)?,
                customer_email: row.get(6)?,
                status: AppointmentStatus::from_str(&row.get::<_, String>(7)?)
                    .unwrap_or(AppointmentStatus::Scheduled),
                created_at: row.get::<_, String>(8)?.parse::<DateTime<Utc>>().unwrap(),
                updated_at: row.get::<_, Option<String>>(9)?
                    .and_then(|s| s.parse::<DateTime<Utc>>().ok()),
            })
        })?
        .collect::<SqlResult<Vec<_>>>()?;

        Ok(appointments)
    }
}
