<div align="center">
  <img src="assets/icon.png" alt="" width="88" height="88" />
  <h1>Realistic Winter & Snow Overhaul Snow Fix</h1>
  <p>Euro Truck Simulator 2 ve American Truck Simulator haritalarının kendisini karla kaplar ve yeşil kalan yüzeyleri düzeltir.</p>
  <p>
    <a href="https://github.com/Nitoeus/Realistic-Winter-Snow-Overhaul-Snow-Fix/releases/latest"><strong>İndir</strong></a> ·
    <a href="CHANGELOG.md">Sürüm geçmişi</a> ·
    <a href="LICENSE">GPL-3.0</a>
  </p>
  <p><a href="README.md">English</a> · <strong>Türkçe</strong></p>
  <img src="docs/images/tr.png" alt="Euro Truck Simulator 2 için Snow Fix" width="400" />
  <img src="docs/images/ats-tr.png" alt="American Truck Simulator için Snow Fix" width="400" />
</div>

> [!IMPORTANT]
> Bu bir eklentidir, tek başına çalışmaz. Ana mod ile birlikte çalışır; önce onu kurun: Euro Truck Simulator 2 için **[Realistic Winter & Snow Overhaul](https://steamcommunity.com/sharedfiles/filedetails/?id=3857603791)**, American Truck Simulator için **[Realistic Winter & Snow Overhaul - ATS](https://steamcommunity.com/sharedfiles/filedetails/?id=3863390064)**. Oyunun **1.62** sürümü gerekir. ProMods gibi harita modlarıyla birlikte kullanmayın.

## Özellikler

- **İki oyun için de:** Euro Truck Simulator 2 ve American Truck Simulator.
- **Kar haritanın kendisinde**, yalnızca yollarda değil.
- **Yeşil kalan yüzeyleri düzeltir:** yosunlu kayalar, otlu yamaçlar gibi.
- **Kendi oyun dosyalarınızdan oluşturulur:** indirdiğiniz dosyada oyun haritası yoktur.
- **Yalnızca sahip olduğunuz harita DLC'leri** kaplanır.
- **Türkçe ve İngilizce.**

## İndirme

[Son sürüm](https://github.com/Nitoeus/Realistic-Winter-Snow-Overhaul-Snow-Fix/releases/latest) sayfasından `Realistic-Winter-Snow-Overhaul-Snow-Fix-*.exe` dosyasını indirin. Gerekenler:

- Windows 10 veya 11 (64 bit)
- Euro Truck Simulator 2 veya American Truck Simulator, sürüm 1.62
- Oyununuzun ana modu (Steam Workshop): [Realistic Winter & Snow Overhaul](https://steamcommunity.com/sharedfiles/filedetails/?id=3857603791) veya [Realistic Winter & Snow Overhaul - ATS](https://steamcommunity.com/sharedfiles/filedetails/?id=3863390064)
- Boş disk alanı: Euro Truck Simulator 2 için yaklaşık 1,2 GB, American Truck Simulator için 1,4 GB

Dosya imzalı değildir, bu yüzden Windows SmartScreen uyarı gösterebilir. İndirdiğiniz dosyayı aynı sürümdeki `SHA256SUMS.txt` ile karşılaştırabilirsiniz:

```powershell
Get-FileHash .\Realistic-Winter-Snow-Overhaul-Snow-Fix-*.exe
```

## Kullanım

1. Programı açın, oyununuzu seçin, oyun klasörünü kontrol edin ve **Kur** düğmesine basın.
2. Oyunu başlatıp Mod Yöneticisi'ni açın.
3. Snow Fix'i etkinleştirin ve ana modun **üstüne** yerleştirin.

İki oyununuz da varsa her biri için ayrı ayrı kurun. Yeni bir harita DLC'si alırsanız programı tekrar çalıştırın.

**Kaldırmak için** oyunu kapatın, programı açın, oyunu seçin ve **Modu kaldır** düğmesine basın. İsterseniz `Belgeler\Euro Truck Simulator 2\mod` veya `Belgeler\American Truck Simulator\mod` klasöründeki `Realistic Winter & Snow Overhaul Snow Fix.scs` dosyasını kendiniz de silebilirsiniz.

## Güncelleme

Snow Fix açılışta GitHub'da yeni sürüm olup olmadığına bakar ve yalnızca haber verir. Hiçbir şey indirmez; **İndirme sayfasını aç** düğmesi sizi sürüm sayfasına götürür.

<p align="center"><img src="docs/images/update-tr.png" alt="Güncelleme haberi" width="480" /></p>

## Güvenlik ve gizlilik

- Oyun dosyalarınız yalnızca okunur, değiştirilmez. Program mod klasörüne tek bir mod dosyası yazar, modu kaldırırken de yalnızca o dosyayı siler.
- Yönetici izni, hesap ve izleme yoktur. İnternete yalnızca GitHub'da güncelleme aramak için bağlanır.
- Dil seçiminiz `%APPDATA%\Realistic Winter & Snow Overhaul Snow Fix` klasöründedir.

## Derleme

MSVC derleme araçlarıyla [Rust](https://rustup.rs) gerekir.

```powershell
cargo test
powershell -ExecutionPolicy Bypass -File scripts/release.ps1
```

Program `releases/` klasörüne yazılır.

**Oyun güncellenince** değişiklik listelerini yeniden oluşturun, `package/` altındaki `manifest.sii` ve `description.txt` dosyalarında sürümü de değiştirin:

```powershell
cargo run --release --bin build_payload -- "<ETS2 klasörü>" "<ETS2 Snow Fix klasörü>" "<ATS klasörü>" "<ATS Snow Fix klasörü>"
```

Snow Fix klasörü, modun o oyun için paketten çıkarılmış, bitmiş hâlidir. Araç onu özgün oyun dosyalarıyla karşılaştırır ve yalnızca farklı baytları saklar. Mod paketini pencere açmadan oluşturmak için (oyun, klasöründen tanınır):

```powershell
cargo run --release --example build_package -- "<oyun klasörü>" "<çıktı klasörü>"
```

| Klasör | Görev |
| --- | --- |
| `src/services` | Oyunu bulma, modu oluşturma, güncelleme |
| `src/ui` | Pencere |
| `src/bin` | Değişiklik listesini hazırlayan araç |
| `payload` | Programa gömülü değişiklik listeleri ve dokular, oyuna göre |
| `package` | Modun adı, açıklaması ve simgesi, oyuna göre |

## Lisans

Programın kodu [GNU GPL v3.0](LICENSE) altındadır — © 2026 Nitoeus.

Lisans `payload` içindeki dokuları ve değişiklik listelerini, görselleri ve oyunlardan gelen hiçbir şeyi kapsamaz. Euro Truck Simulator 2, American Truck Simulator ve içerikleri SCS Software'e aittir. Bu resmi olmayan bir hayran projesidir, SCS Software ile bağlantısı yoktur.
