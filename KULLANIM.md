# HoverDock 4.1.0 · Windows x64

## 4.1.0
- **Dil:** Settings → General altında Otomatik ya da altı dilden birini (İngilizce, Almanca, İspanyolca, Fransızca, Rusça, Türkçe) seç. Otomatik, sistem dilini kullanır. Bu kılavuzdaki İngilizce menü adları Türkçe arayüzde çevrilmiş görünür.
- **Claude Code izinleri:** Yapay zeka ve geliştirici sayfasında kancaları aç, sonra izin isteklerini adadan yanıtlamayı etkinleştir. Uzun isteklerde İzin ver düğmesi metnin sonuna kaydırınca açılır. Bir dakika yanıt vermezsen Claude Code terminalde sorar.
- **Limit halkaları:** Claude ve Codex limitlerinin kalanı ana sayfada halka olarak görünür.
- **Uygulama bildirimleri:** Ayarlar → Uygulama bildirimleri ile Windows bildirimlerini çentikte göster. Varsayılan olarak kapalıdır.
- **Canlı takvimler:** Çalışma alanları sayfasına Google veya Outlook iCal bağlantısını yapıştır. Toplantıdan beş dakika önce Katıl düğmesiyle hatırlatır.
- **Kısayollar:** Settings → Shortcuts altında bir kısayola tıkla ve yeni tuşlara bas. Backspace kaldırır, Esc vazgeçer. AltGr, Ctrl + Alt sayılır: Ctrl + Alt + Q açıkken Türkçe Q klavyede AltGr + Q ile @ yazılamaz. Böyle bir çakışmada HoverDock uyarır.
- **Ekrandan metin:** Alt + Shift + T'ye bas ve alanı seç. Metin kopyalanır. Çevir düğmesi Ses sayfasındaki yapay zeka anahtarını kullanır.
- **Prompter:** Metnini Çalışma alanları sayfasında yaz. Boşluk oynatır, oklar hızı değiştirir. Ekran paylaşımında görünmez.
- **Yedek:** Ayarlar → Yedek ile dışa ve içe aktar. API anahtarları ve takvim bağlantıları yedeğe girmez.

## 4.0.8
Zamanlı şarkı sözleri, oynatma yönüne göre yumuşak geçişle değişir.

AI yanıtı beklenirken 3×3 gösterge belirir. İlk metin geldiğinde kaybolur. Azaltılmış hareket ayarında sabit kalır.

## 4.0.7
- Workspaces → Window Pocket içinde uygulama veya pencere adına göre arama yapın. Pocketed yalnızca saklananları gösterir.
- Assistant içinde Plan ile adımları izleyin, Graph ile akış oluşturun. Review için bir metin dosyası ekleyip istediğiniz değişikliği yazın. Keep ve Discard ile her bölümü inceleyin. Copy patch seçiminizi dosya başına panoya alır. Dosyalar otomatik değişmez.
- Model uygun biçimde yanıt verirse plan, akış ve birleşik diff görünümleri açılır. Diğer yanıtlar metin veya kod olarak gösterilir. Adım ve inceleme seçimleri oturumluk tutulur.

## Assistant

Standart adada yıldız simgesini seç. Sekme sabitlenmediyse sağdaki yıldızla açabilir veya + menüsünden Assistant ekleyebilirsin. Native compact modunda standart panel bulunmaz.

- **Codex CLI ve Claude Code** bilgisayarda kuruluysa kendi oturumlarını kullanır. Gerekirse ilgili uygulamadan giriş yap. Komut satırı sağlayıcıları yanıtı tamamlandığında gösterir. Komutlar ve dosya düzenleme araçları bu sohbet için açılmaz. T3 Code'un oturumları ve giriş bilgileri aktarılmaz.
- **Ollama** yerel model içindir. Start Ollama yerel sunucuyu başlatır. Listeden kurulu bir model seç. Model indirilmez. Sunucu çalışmaya devam edebilir, modelin son istekten 30 saniye sonra bellekten çıkarılması istenir.
- **OpenAI, Gemini ve Groq** için API keys ile Voice ayarlarına git, ilgili sağlayıcının anahtarını kaydet ve Assistant'a geri dön. Model alanı boşsa varsayılan kullanılır. Bulut servisleri hesabına göre ücretlendirebilir. HTTP bağlantılarında yanıt parçalar geldikçe görünür.
- **New chat / Ctrl+N** yeni sohbet açar. Sağlayıcı ve model ilk mesajdan sonra sabitlenir. Project name sohbetleri başlığa göre gruplar, proje klasörüne erişim vermez. Bir seferde bir istek çalışır. Stop isteği keser, sağlayıcının daha önce yaptığı işlemi geri almaz.
- Yazı alanındaki + seçilen UTF-8 metin veya kod dosyasını (en fazla 24 KB) yalnızca o mesajla gönderir. Son 14 geçmiş mesajı bağlam olarak kullanılabilir. Gizli bilgi içeren dosya ekleme. Yanıtta alıntılanan dosya içeriği sonraki mesajlara taşınabilir.
- **Save on this PC** varsayılan olarak kapalıdır. Açınca en fazla 12 sohbetin son 40 mesajı yerel WebView depolamasında şifrelenmeden tutulur. Kapatmak kayıtları kaldırır. Dosyanın kendisi geçmişe yazılmaz. Delete iki tıklamayla seçili sohbeti siler. Servislerin kendi geçmiş politikaları ayrıdır.

## Yeni ana ekran

+ panelindeki iki kutuyla saat ve ajanda, hava durumu, görevler, müzik ve odak arasından iki farklı kart seç. Done ile kaydet. Altta ilk beş uygulama ve All apps bulunur. Komutları Launcher'dan çalıştır. Dişli altında ses, mikrofon, hızlı çark ve ayarlar bulunur. Kapalı adada zamanlayıcı çalışırken parça adına tıklamak oynatıcıyı açar. Üst kenara dosya bırakınca Shelf açılır, Back ile önceki görünüme dönülür.

## Ada sekmeleri

Açık adada sekmelerin sonundaki + işaretine bas. + ile ekle, − ile kaldır, oklarla sırala. En az bir sekme kalır. Done ile kaydet, Cancel veya Esc ile vazgeç. Reset ve ardından Done varsayılan sırayı geri getirir. Home gizliyken de logoya tıklayarak ana sayfaya dönebilirsin. Bu düzenleyici standart ada içindir.

## Müzik ve hava durumu

Spotify veya Windows medya oturumu açan başka bir uygulamada bir parça başlat. Music ekranında oynatma çizgisini sürükleyebilir, şarkıyı değiştirebilir ve sistem sesini ayarlayabilirsin. Oynatıcının rengi kapaktan alınır. Albüm kapağı yoksa nota simgesi kullanılır. Synced lyrics seçeneği Live activity ayarlarına gider. Müzik çalarken plak döner. Sağ panelde Enable lyrics seçilince şarkı ve sanatçı adı LRCLIB’e gönderilir. Zamanlı sözler şarkıyla ilerler, düz sözler kaydırılabilir. Live activity → Synced lyrics ile kapatabilirsin.

Hava durumu için ana ekrandaki Choose your city düğmesini kullan. Ada üzerindeki kartı seçerek beş günlük tahmin ile hissedilen sıcaklık, nem ve rüzgâr bilgilerini açabilirsin. Yenilikler penceresinde Previous versions ile eski sürüm notlarını görebilirsin.

## Yeni dock

Standart modda açık panel koyu ve opaktır. Ana sayfa en fazla beş uygulama ve All apps kısayolunu gösterir. Launcher içinde / tuşuyla aramayı aç. Esc aramayı temizler. Tek bir uygulama veya bağlantı eşleştiğinde Enter ile açabilirsin. Komutlarda Enter önce eşleşmeye odaklanır. View all ile tüm komutlara erişebilirsin. Dar ekranlarda panel genişliği otomatik ayarlanır. Kompakt yerel mod, sade metin göstergesini kullanmaya devam eder.

## İlk kullanım

**Ctrl + Alt + Q** çarkı açar. HoverDock içindeyken **Tab** da çalışır. Metin yazarken Tab normal davranır. **Ctrl + Alt + Boşluk** adayı açar. Koyu renkler korunur.

**System → Live activity → Native compact mode** seçeneğini açıp uygulamayı tamamen kapat ve yeniden başlat. Yerel mod, küçük bir üst gösterge ve metin etiketli Direct2D çark kullanır. Üst göstergeye sol tıklamak etkinlik sayfasını, sağ tıklamak çarkı açar. Ayarları gizlediğinde pencere üç saniye sonra bellekten çıkar. Geçici form verilerini önce kaydet. Tam ada görünümü, kapak resimleri, adaya dosya sürükleme ve sesli giriş için standart modu kullan.

## Quick Wheel

**Appearance → Quick Wheel** ekranında dilimleri sürükleyerek yer değiştir. Düzen saat 12 yönünden başlayarak saat yönünde ilerler. Browser, Editor veya Game profili özelleştirilmedikçe varsayılan düzen kullanılır. Oyunların işlem adlarını .exe olmadan virgülle ayır. Profili denemek için ilgili uygulamadayken Ctrl + Alt + Q kullan.

Folder ikinci halkayı açar. Macros alanında kayıtlı uygulama ve komutlardan en fazla sekiz adım seç. Makro adımları sırayla başlatır, bir işlemin tamamlanmasını beklemez. Release to select açıkken kısayolu basılı tutup bir dilime işaret et ve Q tuşunu bırak. XButton1 seçeneği faredeki geri komutunu engellemez.

## Workspaces

**Workspace → Workspaces** altında açılacak uygulamaların Başlat menüsündeki adlarını virgülle ayır. Gaming oyun modunu açar. Development geliştirici araçlarına gider. Study odak sayacını başlatır ve notları açar. Streaming, HoverDock uyarılarını sessize alır. Yayın bitince Resume notifications düğmesine bas. Windows bildirimlerine dokunulmaz. Mikrofonu açma ve kapatma düğmeleri Live activity sayfasında bulunur.

Window Pocket'ta Pocket ile küçült, Restore ile geri al. Sürükleme seçeneğini açarsan pencereyi ekranın üst orta bölümüne taşıyıp bırakabilirsin. Windows’un pencere yerleştirme özelliği bu hareketi yakalayabilir. Pencereler normal görev çubuğundan da geri yüklenebilir.

File tools için dosyayı rafa ekle. Kaynağı ve biçimi seçip Convert düğmesine bas. WebP, 1280 piksel kutuya sığan PNG, MP3, H.264 MP4 ve ZIP çıktıları asıl dosyanın yanına farklı adla eklenir. ZIP için Windows tar.exe kullanılır. Çıktı rafta görünür. Yerel ağ üzerinden QR paylaşımını ayrıca başlatabilirsin.

Upcoming meetings, elle girilen veya .ics dosyasından alınan yerel saatli ve UTC etkinliklerini hatırlatır. Yinelenen etkinlikler ve sürekli eşitleme için Live calendars kullan. Uygulama açıkken beş dakika önce hatırlatır.

Action extensions bölümünde mevcut komutlara ve uygulamalara düğmeler ekleyen JSON dosyaları içe aktarılabilir. Her kart en fazla sekiz eylem içerir. İçe aktarma işlemi komut çalıştırmaz. Bir örnek aşağıda.

```json
{"name":"Development","actions":["cmd:git","app:explorer"]}
```

## Görev çubuğu

**Appearance → Taskbar → Companion bar** seçeneği, Windows görev çubuğunun üstünde ortalanmış ayrı bir çubuk açar. En fazla yedi uygulama grubunu gösterir. Uygulamaya tıklayarak aynı gruptaki pencereler arasında geç. Fare tekeri eşleşen ses oturumlarının seviyesini değiştirir. Ortam başlığına tıklamak çalmayı duraklatır veya sürdürür. Başlık üzerinde kaydırmak parça değiştirir. Desk düğmeleri sanal masaüstlerini değiştirir.

Smart opacity ve Auto-hide bu ek çubuğa uygulanır. Windows’un simge yerleşimi ve otomatik gizleme ayarları değişmez. Island taskbar mevcut Windows görev çubuğu şekillendirmesidir ve bağımsız çalışır.

## Etkinlikler ve gizlilik

- Live activity içindeki dinleyiciler isteğe bağlıdır. Mikrofon göstergesi varsayılan girişteki etkin ses oturumlarını kontrol eder. Ses kaydetmez.
- Bluetooth pil yüzdesi yalnızca sürücü bu bilgiyi verirse görünür. Şarj ve pil uyarıları sistem pili olan cihazlar içindir.
- Downloads, varsayılan İndirilenler klasöründeki .part, .crdownload ve .download dosyalarını takip eder. Dosya boyutunu ve hızını gösterir. Başka klasörleri veya tarayıcı geçmişini taramaz.
- Synced lyrics açıldığında sistem medya oturumundaki sanatçı ve parça adı LRCLIB hizmetine gider. Eşleşen zamanlı söz varsa oynatıcıda görünür.
- Developer status, çalışma klasöründeki Git durumunu, bugünün en yeni yerel Codex oturumundaki son olayları ve etkin Claude Code durumunu gösterir. Codex tarafında son 96 KiB okunur. Build & commands bölümünden kayıtlı komut başlatılabilir. Yerel port listesi Developer tools içindedir.
- Geçmiş son 60 HoverDock bildirimini bellekte tutar. Clear ile temizlenebilir. Uygulamayı tamamen kapatınca silinir.
- Game mode tam ekran sırasında bazı arka plan kontrollerini seyrekleştirir. Standart moddaki animasyonları duraklatır.


## Standart modun kısayolları

## Kenar çubuğu

Sol üstteki oka basarak kenar çubuğunu daraltıp genişletebilirsin. Ctrl + K ile sayfa ara. Enter ilk sonucu açar. Seçili grubun adına tıklayarak alt sayfaları gizleyebilir veya tekrar gösterebilirsin. Sağdaki simgeler hızlı halkayı, uyanık kalma modunu, uygulama seslerini ve çıkış penceresini açar.

## Varsayılan hızlı halka

HoverDock ana penceresinde veya ada odaktayken Tab'a bas. Yazı alanlarında normal Tab davranışı korunur. Herhangi bir uygulamadan Ctrl + Alt + Q ile açabilirsin. Ayarlarda “Tab for quick wheel” kapatılabilir.

- Sekiz dilim arasında Tab ve yön tuşlarıyla dolaş. Enter ile çalıştır veya en üstten başlayarak saat yönünde 1–8 tuşlarını kullan.
- Launcher'da sabitlediğin ilk üç uygulama ilk üç dilimi alır. Boş dilimler için Windows'ta Edge, Claude ve VS Code aranır. Bulunamazlarsa sırasıyla uygulama listesi, hızlı not ve pano gösterilir.
- Albüm kapağına tıklayarak oynat veya duraklat. Üzerinde kaydırarak parça değiştir. Hoparlör sistem sesini açıp kapatır. Nota simgesi müzik panelini açar.
- Anahtar simgesi ikinci halkayı açar. Buradan ekran alıntısı, hızlı not, pano, zamanlayıcı, geri, uyku engelleme, görev çubuğu ve uygulamalara erişebilirsin.
- Hızlı notta Enter kaydeder, Shift + Enter satır ekler. Kayıtlar Tasks → Notes alanına eklenir.
- Esc ile geri dön. Ana halkada Esc veya dışarı tıklama pencereyi kapatır.

## Windows görev çubuğunun görünümü

Appearance → Taskbar altında Orbit, Compact veya Float görünümü seç. Windows görev çubuğunun şeklini değiştirmek için Island taskbar seçeneğini aç. Kapatınca normal görünüme dönülür.

Timer progress, açık veya simge durumuna küçültülmüş ana pencerenin görev çubuğu düğmesinde zamanlayıcı ilerlemesini gösterir. Tray shortcut, sistem tepsisi simgesine sol tıklamayı halkaya bağlar. Sağ tuş menüsünde Open HoverDock ana pencereye döner.

## Geliştirme

Rust, Windows MSVC derleme araçları, WebView2 ve Node.js ile proje kökünde çalıştır.

```powershell
npm.cmd ci
npm.cmd run dev
node --test tests/wheel.test.cjs tests/lyrics.test.cjs
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib
npm.cmd run build -- --bundles nsis --ci
```

Kaynak koddan derlenen sürümde otomatik güncellemeler varsayılan olarak kapalıdır. Ekran kaydı için isteğe bağlı FFmpeg kurulumunu [bin/README.md](bin/README.md) dosyasında bulabilirsin.
