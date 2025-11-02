# Randevu Yönetim Uygulaması

Flutter ve Rust kullanılarak geliştirilmiş modern bir randevu yönetim uygulaması.

## 📱 Özellikler

- ✅ Randevu oluşturma ve düzenleme
- ✅ Randevu listeleme ve arama
- ✅ Randevu durumu takibi (Planlandı, Onaylandı, Tamamlandı, İptal, Gelmedi)
- ✅ Müşteri bilgileri yönetimi (Ad, Telefon, Email)
- ✅ SQLite veritabanı ile yerel veri saklama
- ✅ Rust backend ile yüksek performans

## 🚀 Gelecek Özellikler

- 📧 Email ile randevu hatırlatma
- 📱 SMS ile randevu hatırlatma
- 💳 Ödeme sistemi entegrasyonu
- 👥 Berber/Kuaför gibi özel sektörler için özelleştirmeler
- 📊 Raporlama ve analitik
- 🔔 Bildirim sistemi

## 🛠️ Teknoloji Stack

### Frontend
- **Flutter**: Modern, cross-platform UI framework
- **Material Design 3**: Modern ve kullanıcı dostu arayüz

### Backend
- **Rust**: Yüksek performanslı, güvenli backend
- **SQLite**: Hafif ve hızlı veritabanı
- **Flutter Rust Bridge**: Flutter ve Rust arasında köprü

## 📋 Gereksinimler

- Flutter SDK (>=3.0.0)
- Rust (latest stable)
- Cargo
- Android Studio / Xcode (mobil geliştirme için)

## 🔧 Kurulum

### 1. Repository'yi klonlayın

```bash
git clone <repository-url>
cd rustyflutter-app
```

### 2. Flutter bağımlılıklarını yükleyin

```bash
flutter pub get
```

### 3. Rust bağımlılıklarını yükleyin

```bash
cd rust
cargo build --release
cd ..
```

### 4. Flutter Rust Bridge kodlarını generate edin

```bash
flutter_rust_bridge_codegen generate
```

### 5. Uygulamayı çalıştırın

```bash
flutter run
```

## 📁 Proje Yapısı

```
rustyflutter-app/
├── lib/
│   ├── main.dart              # Ana uygulama
│   ├── models/                # Veri modelleri
│   │   └── appointment.dart
│   ├── screens/               # UI ekranları
│   │   ├── home_screen.dart
│   │   └── appointment_form_screen.dart
│   ├── services/              # Servis katmanı
│   │   └── appointment_service.dart
│   └── rust/                  # Rust API bridge
│       └── api.dart
├── rust/
│   ├── src/
│   │   ├── lib.rs            # Ana Rust kütüphane
│   │   ├── models.rs         # Rust modelleri
│   │   └── database.rs       # Veritabanı işlemleri
│   └── Cargo.toml            # Rust bağımlılıkları
├── pubspec.yaml              # Flutter bağımlılıkları
└── README.md
```

## 🎯 Kullanım

### Randevu Oluşturma

1. Ana ekrandaki "+" butonuna tıklayın
2. Randevu bilgilerini doldurun:
   - Başlık
   - Açıklama
   - Müşteri adı
   - Telefon (opsiyonel)
   - Email (opsiyonel)
   - Tarih ve saat
   - Durum
3. "Kaydet" butonuna tıklayın

### Randevu Düzenleme

1. Ana ekranda bir randevuya tıklayın
2. Bilgileri güncelleyin
3. "Güncelle" butonuna tıklayın

### Randevu Silme

1. Ana ekranda silmek istediğiniz randevunun yanındaki çöp kutusu ikonuna tıklayın
2. Onay dialogunda "Sil" butonuna tıklayın

## 🔒 Veri Güvenliği

- Tüm veriler yerel SQLite veritabanında saklanır
- Rust'ın memory safety özellikleri ile güvenli veri işleme
- Flutter'ın güvenlik katmanı ile korumalı UI

## 🤝 Katkıda Bulunma

1. Fork edin
2. Feature branch oluşturun (`git checkout -b feature/amazing-feature`)
3. Değişikliklerinizi commit edin (`git commit -m 'feat: Add amazing feature'`)
4. Branch'inizi push edin (`git push origin feature/amazing-feature`)
5. Pull Request açın

## 📝 Lisans

Bu proje MIT lisansı altında lisanslanmıştır.

## 👨‍💻 Geliştirici

Yavuz Elçil

## 📧 İletişim

Sorular veya öneriler için issue açabilirsiniz.

---

⭐ Bu projeyi beğendiyseniz yıldız vermeyi unutmayın!
