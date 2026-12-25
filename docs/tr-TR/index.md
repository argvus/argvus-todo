---
title: ARGVUS TODO
description: Linux masaüstü için yerel bir görev yöneticisi. Pencerede veya terminalde çalışır.
---

# ARGVUS TODO

ARGVUS TODO projelerinizi, bölümlerinizi ve görevlerinizi bilgisayarınızda saklar. Bir pencere (GTK 4) ve bir terminal arayüzü (Ratatui) vardır; ikisi de aynı verileri gösterir. Hiçbir veri bir sunucuya gönderilmez.

ARGVUS TODO bağımsız bir projedir. ARGVUS masaüstü olmadan çalışır. `argvus` paketi kuruluysa `argvus todo` komutu da onu başlatır.

```bash
argvus-todo                 # pencere; ekran yoksa terminal arayüzü
argvus-todo --gui           # pencere
argvus-todo --tui           # terminal arayüzü
argvus-todo quick-add       # tek bir görev eklemek için küçük bir katman
```

## Düzen

İşleriniz üç düzeyde organize edilir:

- **Proje**: en büyük grup. Örneğin "Ev" veya "Web sitesi".
- **Bölüm**: bir projenin içindeki liste. Örneğin "Sıradaki" veya "Beklemede".
- **Görev**: başlığı (en fazla 500 karakter) ve isteğe bağlı açıklaması (en fazla 10000 karakter, satır sonlarına izin verilir) olan öğe.

Proje ve bölüm adları en fazla 120 karakter olabilir. Başlıklar ve adlar baştan ve sondan boşluklardan arındırılır, boş olamaz ve denetim karakteri içeremez. Açıklamalar da arındırılır; boş bir açıklama silinir.

## Tamamlama ve silme

Bir görevi **tamamlamak** geri alınabilir. Tamamlanan görev, bulunduğu bölümün sonundaki **Tamamlananlar (n)** alanına taşınır. Özgün konumunu korur, bu yüzden geri yüklendiğinde eski yerine döner. Tamamlamak veya geri yüklemek için **Boşluk** tuşuna basın (ya da görevin menüsünü kullanın). Tamamlananlar alanı genişletilebilir veya daraltılabilir. Ayarlar, bu alanın başlangıçta açık olup olmayacağını belirler.

**Silme** kalıcıdır ve tamamlamadan ayrıdır. ARGVUS TODO her zaman önce onay ister ve odağı **İptal** düğmesine verir. Bir projeyi silmek, onun bölümlerini ve görevlerini de siler. Bir bölümü silmek, onun görevlerini de siler. Onay penceresi, silinecek bölüm ve görev sayılarını gösterir.

## Arama

Pencerede veya terminal arayüzünde **/** tuşuna basarak bölümlerin üstündeki arama çubuğuna gidin. Yazdıkça açık projenin bölümlerini ve görevlerini süzer; diğer projeler aranmaz.

- Büyük-küçük harf ve aksanlar fark etmez: `secao` “Seção” sonucunu bulur. Kelimenin bir parçası yeter. Birden fazla kelimede hepsinin bulunması gerekir, sıra önemli değildir; her kelime bölüm adında, görev başlığında veya görev açıklamasında olabilir.
- Adıyla bulunan bölüm tüm görevlerini gösterir. Aksi halde yalnızca eşleşen görevler kendi bölümünün altında görünür. Tamamlanmış görevler ve daraltılmış bölümlerdeki görevler de bulunur; kayıtlı daraltma durumu değişmez. Sayaçlar ve ilerleme yine projenin toplamını gösterir.
- **Enter** veya **Aşağı** sonuçlara götürür, **Esc** aramayı temizler. **/** tuşuna yeniden basmak metni seçer; yazdığınız metin onun yerine geçer.
- Arama sırasında tamamlama, düzenleme ve silme olağan şekilde çalışır; bölümleri daraltma ve öğeleri taşıma kapalıdır. Proje, bölüm veya görev oluşturmak aramayı sonlandırır. Proje değiştirmek metni korur ve yeni projede arar.
- Projede bölüm yoksa arama çubuğu gösterilmez.

## Pencere

Pencere, ARGVUS Kontrol Merkezi'nin boyutu olan `1380 × 840` ile açılır; ARGVUS'ta yüzer ve ekranın ortasında durur. Pencerede **Projeler** listesinin bulunduğu bir kenar çubuğu vardır; bu liste her projede kaç bekleyen görev olduğunu gösterir. Ayrıca **Yeni proje** (p), **Yedeklemeler ve dışa aktarma** (b) ve **Ayarlar** (,) girişleri bulunur. Sağdaki pano, seçili projenin adı ve özetiyle (bekleyen, tamamlanan ve toplam görevler) başlar. Her bölüm, adının yanında bekleyen ve tamamlanan sayılarını gösterir. Bir bölümün başlığındaki **+** düğmesi o bölüme görev ekler (**n** geçerli bölümde aynısını yapar). Yanındaki kalem düğmesi bölümü yeniden adlandırır (**e** veya **F2** ile aynı). Pano ayrıca tamamlananlar alanlarını ve **Bölüm ekle** düğmesini gösterir.

Bir bölüm başlığının herhangi bir yerine tıklayarak veya seçili başlıkta Enter tuşuna basarak bölümü daraltabilir ya da genişletebilirsiniz. Başlığın başındaki ok yalnızca durumu gösterir: bölüm genişken aşağı, daralmışken yana bakar ve durum değiştiğinde kısa süre döner. Bölümün işlem menüsünde yine **Bölümü daralt** veya **Bölümü genişlet** seçeneği bulunur. Daraltılmış bir bölüm yalnızca başlığını gösterir; görevleri, **Görev ekle** satırı ve tamamlananlar alanı gizlenir. Proje başlığındaki **Tümünü daralt** veya **Tümünü genişlet** düğmesi (Shift+C) projenin tüm bölümlerinde aynı işlemi yapar: açık bölüm varsa hepsi daralır; hepsi daralmışsa hepsi genişler. Durum veritabanında saklanır; bu yüzden terminal arayüzü ve pencere aynı durumu gösterir.

Hiçbir metin alanı odakta değilken pencerede kullanılan kısayollar:

| Tuş | İşlem |
|---|---|
| Sol / Sağ | Kenar çubuğu ile pano arasında geçiş |
| Yukarı / Aşağı | Seçimi taşı |
| / | Arama çubuğuna git |
| Boşluk | Seçili görevi tamamla veya geri yükle |
| n | Yeni görev (panoda) veya yeni proje (kenar çubuğunda) |
| s | Yeni bölüm |
| p | Yeni proje |
| e, E veya F2 | Seçili öğeyi düzenle |
| d veya Delete | Seçili öğeyi sil (onaydan sonra) |
| Alt + Yukarı / Aşağı | Seçili öğeyi yukarı veya aşağı taşı |
| b | Yedeklemeler ve dışa aktarma |
| Virgül | Ayarlar |
| c | Seçili satırın bölümünü daralt veya genişlet |
| Shift + C | Projenin tüm bölümlerini daralt veya genişlet (Shift tuşu belirler, Caps Lock değil) |
| Esc | Önce etkin aramayı temizler; yoksa geri döner veya kenar çubuğundayken pencereyi kapatır |

Düzenleyicide Tab sonraki alana geçer, **Ctrl+S** veya **Ctrl+Enter** kaydeder, Esc iptal eder. **Ctrl+P**, bir görev açıklamasında **Yaz** ve **Önizleme** sekmeleri arasında geçiş yapar. Yedeklemeler sayfasında **c** yedek oluşturur, **x** ise JSON dışa aktarır.

ARGVUS TODO veritabanını her saniye denetler. Terminal arayüzünde veya komut satırında bir görev değişirse pencere kendiliğinden güncellenir.

Her görev başlığının altında pano, açıklamayı en fazla dört satıra kadar Markdown biçiminde gösterir; tam metin ipucunda görünür. Açıklama için **Yaz** ve **Önizleme** adında iki sekme vardır; açıklama etiketinin yanında yer alırlar ve her seferinde yalnızca biri tam genişlikte gösterilir. Düzenleyici **Yaz** sekmesinde açılır; bu sekmede metin alanı ve altında Markdown sözdizimini listeleyen bir satır bulunur. **Önizleme** sekmesi biçimlendirilmiş metni gösterir. Desteklenenler: başlıklar, **kalın**, *italik*, ~~üstü çizili~~, `satır içi kod`, kod blokları, madde, numaralı ve iç içe listeler, `[x]` görev listeleri, alıntılar, yatay çizgiler ve bağlantılar. Yalnızca `http`, `https` ve `mailto` bağlantıları tıklanabilir; ham HTML düz metin olarak gösterilir. Açıklama yazdığınız gibi kaydedilir.

Ölü tuşlar ve Compose tuşu, pencerenin metin alanlarında ve hızlı ekleme katmanında vurgulu harfler oluşturur (örneğin ´ ardından a, á yapar), bir giriş yöntemi olmadan da. Terminal arayüzü de bunları kabul eder; başlatıcıdan açıldığında da (güncellenmiş `argvus` paketi gerekir).

## Hızlı ekleme

`argvus-todo quick-add`, tek bir görev eklemek için küçük bir katman açar. Başlığı yazın, süzülebilir listeden bölümü seçin ("Proje › Bölüm" olarak görünür) ve Enter'a basın. Ekleme yapılınca katman kapanır. Yukarı ve Aşağı bir bölüm seçer, Tab sonraki alana geçer, Esc katmanı kapatır. Masaüstü girdisinde ayrıca **Hızlı ekleme** işlemi vardır. layer-shell destekleyen bir Wayland derleyicisinde katman olarak görünür; aksi halde küçük, normal bir pencere olur.

## Terminal arayüzü

`argvus-todo --tui` ile başlatın. En küçük boyut 60 sütun × 18 satırdır.

Bölümler genişletildiğinde ▾, daraltıldığında ▸ gösterir. `c` seçili satırın bölümünü daraltır veya genişletir, `Shift+C` projenin tüm bölümleri için aynısını yapar; bölüm başlığında Enter da bölümü daraltır veya genişletir. Daraltılmış bölüm yalnızca başlığını gösterir. Bölüm başlığındaki `e` veya F2 bölümü yeniden adlandırır. Pano, her bölümde bekleyen ve tamamlanan görev sayısını, her görev başlığının altında ise açıklamasının ilk satırını Markdown işaretleri olmadan gösterir. Görev düzenleyicisi dışında terminal arayüzü fareyi hiçbir zaman yakalamaz: diğer her sayfada terminal kendi imlecini, seçimini, kopyalamasını ve sağ düğmeyle yapıştırmayı korur; arayüzde fare denetimi yoktur.

Bir görevde `v`, biçimlendirilmiş açıklamasını salt okunur bir açılır pencerede açar; açıklaması olmayan görevde "Bu görevin açıklaması yok." uyarısı gösterilir. Pencerede ↑↓ / j k, PgUp / PgDn ve Home / End ile kaydırılır, Enter görev düzenleyicisini açar, Esc, q veya v pencereyi kapatır.

Bir görevde Enter görev düzenleyicisini açar: Başlık alanı ve Açıklama alanı olan bir sayfa. Açıklamanın iki sekmesi vardır, **Yaz** (metin) ve **Önizleme** (biçimlendirilmiş Markdown); altında Markdown sözdizimi satırı gösterilir. Pano üzerindeki `n` ve görev ekleme satırı aynı sayfayı boş olarak açar. Tab başlık ile açıklama arasında geçer, Ctrl+P Yaz ile Önizleme arasında geçiş yapar, Önizlemede ↑↓ / j k, PgUp / PgDn ve Home / End kaydırır. Ctrl+S kaydeder, başlık alanında Enter de kaydeder, Esc iptal eder. Başlık zorunludur: başlıksız kaydetme bir hata gösterir ve sayfa açık kalır.

Görev düzenleyicisi tüm genişliği kaplar ve alanlarının yan kenarlıkları yoktur; bu yüzden Shift ile yapılan terminal fare seçimi yalnızca metni kopyalar, kenarlık, kenar boşluğu veya sondaki boşluk eklenmez. Ekranda birden çok satıra bölünen uzun bir paragraf, bu seçimde her satırın sonunda bir satır sonu ile kopyalanır; arayüzün kendi fare seçiminde ise satır sonu eklenmez; tam kopya için Shift ve yön tuşlarıyla (veya Ctrl+A) seçip Ctrl+C'ye basın. Açıklama alanında (**Yaz** sekmesi) ↑ ve ↓, satırları ekranda göründükleri gibi dolaşır; kutunun genişliğinde kırılan uzun paragrafın satırları da buna dahildir ve sütun korunur. İlk satırda ↑ metnin başına, son satırda ↓ metnin sonuna gider. Home ve End satırın başına ve sonuna, **Ctrl+Home** ve **Ctrl+End** metnin başına ve sonuna gider. Shift ile yön tuşları, Home veya End başlıkta ve açıklamada metin seçer; **Ctrl+A** tüm alanı seçer. Yazmak veya yapıştırmak seçimin yerine geçer, Backspace veya Delete seçimi siler. **Ctrl+Z** başlıktaki veya açıklamadaki son değişikliği geri alır; bir kelime veya bir silme dizisi kadar (alan başına en fazla 100 adım), **Ctrl+Y** yeniden uygular. **Ctrl+C** seçimi kopyalar; seçim yoksa tüm alanı kopyalar (Önizlemede seçim Markdown işaretleri olmadan, seçim yoksa açıklama yazıldığı gibi, Markdown ile birlikte) ve durum satırında "Panoya kopyalandı" görünür. **Ctrl+V** panodaki metni başlığa, açıklamaya ve yeniden adlandırma pencerelerine yapıştırır; Wayland'de pano `wl-paste` ile okunur (paket `wl-clipboard`), okunamazsa durum satırı **Ctrl+Shift+V** ile yapıştırmayı önerir, bu terminalin kendi yapıştırmasıdır. Wayland'de kopyalama `wl-copy` ile yapılır (aynı paket); değilse terminalin pano kaçış dizisiyle (OSC 52) yapılır. ARGVUS terminalinde (kitty) terminalin kendi fare seçimiyle seçtiği metin otomatik kopyalanır; **Ctrl+Shift+C** de kopyalar.

Görev düzenleyicisinde sol düğmeyle sürükleme yalnızca başlık veya açıklama içinde metin seçer (Yaz ya da Önizleme), sayfanın geri kalanında seçmez; iki uç karakter de seçime dahildir. Yalnızca tıklamak klavyeyi ve imleci oraya taşır, hiçbir şey kopyalamaz. Düğme bırakıldığında seçim bir kez kopyalanır ve durum satırında "Panoya kopyalandı" görünür. Sürüklerken açıklamanın ilk veya son satırında ya da kutunun dışında kalınırsa metin satır satır kayar ve seçim, metnin başına ya da sonuna varılana kadar genişler. Fare tekerleği açıklamayı üç satır kaydırır; sürüklerken seçimi de genişletir. İmleç olduğu yerde kalır; bir sonraki tuş görünümü ona geri getirir. Yaz ve başlıkta fareyle seçim, Shift ile yön tuşlarıyla yapılan seçimle aynıdır: yazmak onu değiştirir, Backspace/Delete siler, Ctrl+C kopyalar. Önizlemede seçim gösterildiği gibi kopyalanır: biçimli metin, her ekran satırı için bir satır, Markdown işaretleri olmadan. Sağ düğme, Ctrl+V gibi, kullanılan alana panodaki metni yapıştırır. Shift tutulursa fare terminale geri verilir: terminalin kendi seçimi tam ekran satırlarını işaretler, çift tıklama bir kelimeyi seçer, orta düğme de terminaldeki gibi çalışır. Bu seçim de yalnızca metni kopyalar, çünkü alanların kenarlığı yoktur; bu yüzden satırlara bölünmüş paragraflarda her ekran satırı için bir satır sonu eklenir.

| Tuş | İşlem |
|---|---|
| Yukarı / Aşağı, j / k | Seçimi taşı |
| / | Arama çubuğuna git |
| Home / End | İlk veya son satıra git |
| Tab, Sol / Sağ | Proje listesi ile pano arasında geç |
| Enter | Projeyi aç; bölüm başlığında daralt veya genişlet; görevde görev düzenleyicisini aç |
| Boşluk | Seçili görevi tamamla veya geri getir |
| n | Yeni görev (panoda) veya yeni proje (proje listesinde) |
| s | Yeni bölüm |
| p | Yeni proje |
| e veya F2 | Proje veya bölümü yeniden adlandır |
| v | Biçimlendirilmiş açıklamayı göster (pencere: ↑↓ / j k kaydırır, PgUp / PgDn, Home / End; Enter düzenler, Esc, q veya v kapatır) |
| c | Seçili satırın bölümünü daralt veya genişlet |
| Shift+C | Projenin tüm bölümlerini daralt veya genişlet |
| d veya Delete | Seçili öğeyi sil (onaydan sonra) |
| K / J veya Alt + Yukarı / Aşağı | Seçili öğeyi yukarı veya aşağı taşı |
| b | Yedeklemeler (c yedek oluşturur, x JSON dışa aktarır) |
| Virgül | Ayarlar |
| ? | Yardım |
| Esc | Önce etkin aramayı temizler; yoksa geri döner veya proje listesinden çıkar |
| q | Çık (Ctrl+C de çıkar) |

Caps Lock, kitty klavye protokolünü destekleyen terminallerde (kitty destekler) bu tuşları değiştirmez; arayüz, hiçbir metin alanı klavyeye sahip değilken bu protokolü açık tutar. Diğer terminallerde Caps Lock, Shift gibi davranan büyük harf gönderir: Caps Lock açıkken `c`, `Shift+C` gibi davranır.

## Arayüzü seçme

Bayrak verilmeden `argvus-todo` çalıştırıldığında arayüz şu sırayla seçilir:

1. `--gui` veya `--tui` bayrağı.
2. ARGVUS kuruluysa ARGVUS Kontrol Merkezi'ndeki seçim geçerlidir (aşağıya bakın).
3. ARGVUS yoksa `config.toml` içindeki `interface` ayarı.
4. Bir ekran kullanılabiliyorsa (`WAYLAND_DISPLAY` veya `DISPLAY`) pencere; yoksa terminal arayüzü.

ARGVUS kuruluysa ARGVUS Kontrol Merkezi'ndeki seçim geçerlidir: Görünüm → Uygulama Style → Uygulama arayüzleri → ARGVUS TODO (veya `argvus control-center appearance todo`). Ayarlardaki **Varsayılan arayüz** aynı değeri değiştirir ve «ARGVUS Kontrol Merkezi ile paylaşılır» olarak gösterilir. ARGVUS değeri reddederse uygulama bir hata gösterir ve önceki seçimi korur.

Terminal arayüzü bir terminalin dışından (örneğin uygulama menüsünden) başlatılırsa, ARGVUS TODO bunun için `argvus tui-terminal` aracılığıyla bir terminal penceresi açar. Bu, `argvus` paketini gerektirir.

## Tek örnek

Pencere ve terminal arayüzü her biri yalnızca tek bir kopya olarak açılır. Yeniden başlatıldığında ikinci bir kopya açmak yerine açık olan öne getirilir.

- `argvus-todo --gui` açık pencereyi öne getirir; Hyprland altında ayrıca o pencerenin çalışma alanına geçer.
- Bir terminal içinde çalıştırılan `argvus-todo --tui` o terminalde çalışır ve denetlenmez. Bir terminalin dışından (örneğin uygulama menüsünden) başlatılırsa, açık bir terminal penceresi varsa onu öne getirir; bu yalnızca Hyprland altında yapılır.
- Hyprland dışında terminal arayüzünün başlatılması açık bir pencereyle karşılaştırılmaz. `$XDG_RUNTIME_DIR` içindeki `argvus-todo-tui.lock` kilit dosyası yalnızca aynı anda yapılan iki başlatmayı engeller.
- Bayrak olmadan, pencere seçildiğinde `argvus-todo` `--gui` gibi davranır: açık pencereyi öne getirir ve Hyprland altında o pencerenin çalışma alanına geçer.
- Hızlı ekleme (`argvus-todo quick-add`) ayrıdır ve etkilenmez.

## Ayarlar

Ayarları virgül tuşuyla veya kenar çubuğundan açın. Ayarlar yalnızca kaydettiğinizde `config.toml` dosyasına yazılır:

- **Arayüz**: `gui` veya `tui`. Bayrak verilmediğinde kullanılır.
- **Tamamlananları göster**: Tamamlananlar alanlarının başlangıçta açık olup olmayacağı.

Ayarlar sayfasında ayrıca veri klasörü gösterilir ve onu açmak için bir düğme bulunur.

## Verilerinizin konumu

Her şey tek bir klasörde tutulur:

```text
~/.config/argvus/todo/        (veya $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               ayarlar; yalnızca kaydettiğinizde yazılır
├── data/argvus-todo.db       projeleriniz, bölümleriniz ve görevleriniz
├── backups/sqlite/           SQLite yedekleri
├── backups/json/             varsayılan olarak oluşturulan JSON dışa aktarımları
└── exports/                  dışa aktarımlar için önerilen klasör
```

Klasörler yalnızca sizin okuyabileceğiniz şekilde oluşturulur ve dosyalar yalnızca kendi kullanıcınıza aittir. Veriler makinenizin yollarını içermez, bu yüzden klasör olduğu gibi kopyalanabilir.

## Yedeklemeler

Yedekler pencerede (**Yedeklemeler ve dışa aktarma**, ardından **Yedek oluştur**), terminal arayüzünde (**b**, ardından **c**) veya komut satırında oluşturulabilir:

```bash
argvus-todo backup                 # şimdi bir yedek oluştur
argvus-todo backups                # yedekleri en yeniden en eskiye listele
argvus-todo backups --json         # aynı listeyi JSON olarak göster
argvus-todo verify FILE            # bir yedeği denetle ve içeriğini say
```

Bir yedek, `argvus-todo-2026-12-15_22-30-00.db` gibi bir adla kaydedilen eksiksiz bir SQLite dosyasıdır. Uygulama kullanılırken bile tutarlıdır. Yedekler otomatik olarak silinmez: artık gerekmeyen eski dosyaları kendiniz kaldırın.

### Geri yükleme

```bash
argvus-todo restore FILE
```

Geri yükleme önce dosyayı denetler. Ardından mevcut verileri `backups/sqlite/` içinde `argvus-todo-before-restore-….db` adlı bir güvenlik yedeği olarak kaydeder, eski yedekleri geçerli biçime getirir ve verileri değiştirir. Açık pencereler ve terminal arayüzleri geri yüklenen verileri gösterir. `--yes` olmadan komut bir terminalde onay ister; terminal yoksa çalışmaz.

Aynı geri yükleme arayüzlerde de vardır. Pencerede **Yedekler ve dışa aktarma** (`b`) bölümünü açın: liste her yedeği gösterir ve birini seçmek geri yüklemeden önce onay ister. **Dosyadan geri yükle…** bir dosya penceresi açar. Terminal arayüzünde `b`ye basın, Enter ile bir yedek seçin ya da bir yol yazmak için **Dosyadan geri yükle…** seçeneğini kullanın. Onayda ilk odak **İptal** düğmesindedir.

## JSON dışa aktarma ve içe aktarma

Dışa aktarma, tüm projeleri, bölümleri ve görevleri sıralarıyla, tamamlanma durumlarıyla ve tarihleriyle birlikte, ARGVUS TODO olmadan da okunabilen bir JSON dosyasına yazar:

```bash
argvus-todo export-json                 # backups/json/ içine
argvus-todo export-json ~/todo.json     # seçtiğiniz bir yola
```

Pencerenin yedeklemeler sayfasında **JSON dışa aktar** seçeneğini de kullanabilirsiniz (terminal arayüzünde x).

```bash
argvus-todo import-json FILE            # onay ister
argvus-todo import-json FILE --yes      # sormadan içe aktarır
```

İçe aktarma, **tüm verileri** dosyanın içeriğiyle değiştirir. Dosya önce tamamen denetlenir; geçersizse hiçbir şey değişmez. Her bölümde bir `"collapsed"` alanı bulunur (`true` veya `false`). Biçim sürümü 1 olarak kalır: bu alanı olmayan dosya tüm bölümler genişletilmiş olarak içe aktarılır; eski sürümler alanı yok sayar. Geçerliyse, mevcut veriler önce `backups/sqlite/` içinde `argvus-todo-before-import-….db` adlı bir güvenlik yedeği olarak kaydedilir.

Pencere ve terminal arayüzü de dışa ve içe aktarabilir. **Yedekler ve dışa aktarma** sayfasında **JSON olarak dışa aktar** dosyayı varsayılan klasöre kaydeder, **JSON olarak şuraya aktar…** bir hedef sorar (pencerede dosya penceresi, terminal arayüzünde yol), **JSON içe aktar…** ise onaydan sonra tüm verileri seçilen dosyayla değiştirir. Onayda ilk odak **İptal** düğmesindedir.

## Başka bir bilgisayara taşıma

`~/.config/argvus/todo/` klasörünü diğer bilgisayarda aynı konuma kopyalayın. Ya da yalnızca `backups/json/` klasörünü veya bir dışa aktarma dosyasını kopyalayıp orada `import-json` kullanın. Kopya başka bir Linux kurulumunda çalışır ve bir dotfiles deposu onu diğer ayarlarınızla birlikte taşıyabilir.

## Bozuk veritabanı

`data/argvus-todo.db` bozuksa veya bir ARGVUS TODO veritabanı değilse, arayüzler bir ipucu gösterir. Kurtarmak için şunu çalıştırın:

```bash
argvus-todo restore FILE
```

Bozuk dosya silinmez. Veritabanının yanında `argvus-todo.db.damaged.<time>` olarak yeniden adlandırılır ve yedek yeni bir veritabanına geri yüklenir.

## Komut satırı başvurusu

| Komut | Amaç |
|---|---|
| `argvus-todo` | Bayrak veya ayarlarla seçilen arayüzü açar |
| `argvus-todo --gui`, `--tui` | Pencereyi veya terminal arayüzünü açar |
| `argvus-todo quick-add` | Hızlı ekleme katmanını açar |
| `argvus-todo backup` | SQLite yedeği oluşturur |
| `argvus-todo backups [--json]` | Yedekleri listeler |
| `argvus-todo verify FILE` | Bir SQLite yedeğini denetler |
| `argvus-todo restore FILE [--yes]` | Verileri bir yedekle değiştirir |
| `argvus-todo export-json [PATH]` | JSON'a dışa aktarır |
| `argvus-todo import-json FILE [--yes]` | Verileri bir JSON dışa aktarımıyla değiştirir |
| `argvus-todo --help`, `--version` | Yardım ve sürüm |

`argvus` paketi kuruluyken `argvus todo` aynı komutları çalıştırır.
