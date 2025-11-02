import '../models/appointment.dart';
import '../rust/api.dart' as rust_api;

/// Randevu servisi - Rust backend ile iletişim kurar
class AppointmentService {
  /// Tüm randevuları getir
  Future<List<Appointment>> getAllAppointments() async {
    try {
      // Rust API'den randevuları al
      final jsonList = await rust_api.getAllAppointments();
      return jsonList
          .map((json) => Appointment.fromJson(Map<String, dynamic>.from(json)))
          .toList();
    } catch (e) {
      // Hata durumunda boş liste döndür (geliştirme aşaması için)
      return [];
    }
  }

  /// ID'ye göre randevu getir
  Future<Appointment?> getAppointmentById(String id) async {
    try {
      final json = await rust_api.getAppointmentById(id: id);
      if (json != null) {
        return Appointment.fromJson(Map<String, dynamic>.from(json));
      }
      return null;
    } catch (e) {
      return null;
    }
  }

  /// Yeni randevu oluştur
  Future<Appointment> createAppointment(Appointment appointment) async {
    try {
      final json = await rust_api.createAppointment(
        appointment: appointment.toJson(),
      );
      return Appointment.fromJson(Map<String, dynamic>.from(json));
    } catch (e) {
      rethrow;
    }
  }

  /// Randevu güncelle
  Future<Appointment> updateAppointment(Appointment appointment) async {
    try {
      final json = await rust_api.updateAppointment(
        appointment: appointment.toJson(),
      );
      return Appointment.fromJson(Map<String, dynamic>.from(json));
    } catch (e) {
      rethrow;
    }
  }

  /// Randevu sil
  Future<void> deleteAppointment(String id) async {
    try {
      await rust_api.deleteAppointment(id: id);
    } catch (e) {
      rethrow;
    }
  }

  /// Tarihe göre randevuları getir
  Future<List<Appointment>> getAppointmentsByDate(DateTime date) async {
    try {
      final jsonList = await rust_api.getAppointmentsByDate(
        date: date.toIso8601String(),
      );
      return jsonList
          .map((json) => Appointment.fromJson(Map<String, dynamic>.from(json)))
          .toList();
    } catch (e) {
      return [];
    }
  }

  /// Gelecek randevuları getir
  Future<List<Appointment>> getUpcomingAppointments() async {
    try {
      final jsonList = await rust_api.getUpcomingAppointments();
      return jsonList
          .map((json) => Appointment.fromJson(Map<String, dynamic>.from(json)))
          .toList();
    } catch (e) {
      return [];
    }
  }
}
