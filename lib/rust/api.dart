// Rust API için placeholder dosya
// flutter_rust_bridge ile otomatik generate edilecek

// Şimdilik mock implementasyon
Future<List<Map<String, dynamic>>> getAllAppointments() async {
  // Mock data - Rust backend hazır olunca gerçek implementasyon gelecek
  return [];
}

Future<Map<String, dynamic>?> getAppointmentById({required String id}) async {
  return null;
}

Future<Map<String, dynamic>> createAppointment({
  required Map<String, dynamic> appointment,
}) async {
  return appointment;
}

Future<Map<String, dynamic>> updateAppointment({
  required Map<String, dynamic> appointment,
}) async {
  return appointment;
}

Future<void> deleteAppointment({required String id}) async {
  return;
}

Future<List<Map<String, dynamic>>> getAppointmentsByDate({
  required String date,
}) async {
  return [];
}

Future<List<Map<String, dynamic>>> getUpcomingAppointments() async {
  return [];
}
