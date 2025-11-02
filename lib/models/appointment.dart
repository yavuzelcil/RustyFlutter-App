import 'package:uuid/uuid.dart';

/// Randevu model sınıfı
class Appointment {
  final String id;
  final String title;
  final String description;
  final DateTime dateTime;
  final String customerName;
  final String? customerPhone;
  final String? customerEmail;
  final AppointmentStatus status;
  final DateTime createdAt;
  final DateTime? updatedAt;

  Appointment({
    String? id,
    required this.title,
    required this.description,
    required this.dateTime,
    required this.customerName,
    this.customerPhone,
    this.customerEmail,
    this.status = AppointmentStatus.scheduled,
    DateTime? createdAt,
    this.updatedAt,
  })  : id = id ?? const Uuid().v4(),
        createdAt = createdAt ?? DateTime.now();

  /// JSON'dan Appointment oluştur
  factory Appointment.fromJson(Map<String, dynamic> json) {
    return Appointment(
      id: json['id'] as String,
      title: json['title'] as String,
      description: json['description'] as String,
      dateTime: DateTime.parse(json['date_time'] as String),
      customerName: json['customer_name'] as String,
      customerPhone: json['customer_phone'] as String?,
      customerEmail: json['customer_email'] as String?,
      status: AppointmentStatus.fromString(json['status'] as String),
      createdAt: DateTime.parse(json['created_at'] as String),
      updatedAt: json['updated_at'] != null
          ? DateTime.parse(json['updated_at'] as String)
          : null,
    );
  }

  /// JSON'a dönüştür
  Map<String, dynamic> toJson() {
    return {
      'id': id,
      'title': title,
      'description': description,
      'date_time': dateTime.toIso8601String(),
      'customer_name': customerName,
      'customer_phone': customerPhone,
      'customer_email': customerEmail,
      'status': status.toString(),
      'created_at': createdAt.toIso8601String(),
      'updated_at': updatedAt?.toIso8601String(),
    };
  }

  /// Kopyala ve güncelle
  Appointment copyWith({
    String? title,
    String? description,
    DateTime? dateTime,
    String? customerName,
    String? customerPhone,
    String? customerEmail,
    AppointmentStatus? status,
    DateTime? updatedAt,
  }) {
    return Appointment(
      id: id,
      title: title ?? this.title,
      description: description ?? this.description,
      dateTime: dateTime ?? this.dateTime,
      customerName: customerName ?? this.customerName,
      customerPhone: customerPhone ?? this.customerPhone,
      customerEmail: customerEmail ?? this.customerEmail,
      status: status ?? this.status,
      createdAt: createdAt,
      updatedAt: updatedAt ?? DateTime.now(),
    );
  }
}

/// Randevu durumu enum
enum AppointmentStatus {
  scheduled,  // Planlandı
  confirmed,  // Onaylandı
  completed,  // Tamamlandı
  cancelled,  // İptal Edildi
  noShow;     // Gelmedi

  @override
  String toString() {
    switch (this) {
      case AppointmentStatus.scheduled:
        return 'scheduled';
      case AppointmentStatus.confirmed:
        return 'confirmed';
      case AppointmentStatus.completed:
        return 'completed';
      case AppointmentStatus.cancelled:
        return 'cancelled';
      case AppointmentStatus.noShow:
        return 'no_show';
    }
  }

  String toDisplayString() {
    switch (this) {
      case AppointmentStatus.scheduled:
        return 'Planlandı';
      case AppointmentStatus.confirmed:
        return 'Onaylandı';
      case AppointmentStatus.completed:
        return 'Tamamlandı';
      case AppointmentStatus.cancelled:
        return 'İptal Edildi';
      case AppointmentStatus.noShow:
        return 'Gelmedi';
    }
  }

  static AppointmentStatus fromString(String status) {
    switch (status) {
      case 'scheduled':
        return AppointmentStatus.scheduled;
      case 'confirmed':
        return AppointmentStatus.confirmed;
      case 'completed':
        return AppointmentStatus.completed;
      case 'cancelled':
        return AppointmentStatus.cancelled;
      case 'no_show':
        return AppointmentStatus.noShow;
      default:
        return AppointmentStatus.scheduled;
    }
  }
}
