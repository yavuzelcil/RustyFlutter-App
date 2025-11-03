mod models;
mod database;

use models::{Appointment, AppointmentStatus};
use database::Database;
use std::sync::OnceLock;
use anyhow::Result;
use chrono::{DateTime, Utc};

static DB: OnceLock<Database> = OnceLock::new();

/// Veritabanı başlat
fn get_db() -> &'static Database {
    DB.get_or_init(|| {
        // Varsayılan veritabanı yolu
        let db_path = "appointments.db";
        Database::new(db_path).expect("Veritabanı başlatılamadı")
    })
}

/// Tüm randevuları getir
#[flutter_rust_bridge::frb(sync)]
pub fn get_all_appointments() -> Result<Vec<String>> {
    let db = get_db();
    let appointments = db.get_all_appointments()?;
    let json_list: Vec<String> = appointments
        .iter()
        .map(|a| serde_json::to_string(a).unwrap())
        .collect();
    Ok(json_list)
}

/// ID'ye göre randevu getir
#[flutter_rust_bridge::frb(sync)]
pub fn get_appointment_by_id(id: String) -> Result<Option<String>> {
    let db = get_db();
    let appointment = db.get_appointment_by_id(&id)?;
    Ok(appointment.map(|a| serde_json::to_string(&a).unwrap()))
}

/// Yeni randevu oluştur
#[flutter_rust_bridge::frb(sync)]
pub fn create_appointment(appointment_json: String) -> Result<String> {
    let db = get_db();
    let appointment: Appointment = serde_json::from_str(&appointment_json)?;
    db.create_appointment(&appointment)?;
    Ok(serde_json::to_string(&appointment)?)
}

/// Randevu güncelle
#[flutter_rust_bridge::frb(sync)]
pub fn update_appointment(appointment_json: String) -> Result<String> {
    let db = get_db();
    let appointment: Appointment = serde_json::from_str(&appointment_json)?;
    db.update_appointment(&appointment)?;
    Ok(serde_json::to_string(&appointment)?)
}

/// Randevu sil
#[flutter_rust_bridge::frb(sync)]
pub fn delete_appointment(id: String) -> Result<()> {
    let db = get_db();
    db.delete_appointment(&id)?;
    Ok(())
}

/// Tarihe göre randevuları getir
#[flutter_rust_bridge::frb(sync)]
pub fn get_appointments_by_date(date: String) -> Result<Vec<String>> {
    let db = get_db();
    let date_time: DateTime<Utc> = date.parse()?;
    let appointments = db.get_appointments_by_date(date_time)?;
    let json_list: Vec<String> = appointments
        .iter()
        .map(|a| serde_json::to_string(a).unwrap())
        .collect();
    Ok(json_list)
}

/// Gelecek randevuları getir
#[flutter_rust_bridge::frb(sync)]
pub fn get_upcoming_appointments() -> Result<Vec<String>> {
    let db = get_db();
    let appointments = db.get_upcoming_appointments()?;
    let json_list: Vec<String> = appointments
        .iter()
        .map(|a| serde_json::to_string(a).unwrap())
        .collect();
    Ok(json_list)
}

// Flutter Rust Bridge otomatik kod üretimi için gerekli
// flutter_rust_bridge::frb(init);
    