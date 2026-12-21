// Interface text, one "English|translation" pair per line.
// {} stands for any text. {1}, {2}… put the matched parts back, {=1} without translating them.
// {#} stands for a number or a size. A leading @ limits a pattern to labels, away from sentences.
globalThis.HD_TEXT = String.raw`
Desktop|Рабочий стол
Collapse the sidebar|Свернуть боковую панель
Expand the sidebar|Развернуть боковую панель
Search pages (Ctrl+K)|Поиск по страницам (Ctrl+K)
Search|Поиск
Search pages|Искать страницы
Pages|Страницы
Focus timer|Таймер фокуса
Focus|Фокус
About HoverDock|О HoverDock
Running|Запущено
Quick wheel - Tab|Быстрое колесо, Tab
Quick wheel|Быстрое колесо
Quick Wheel|Быстрое колесо
Keep awake|Не давать спать
Sounds on / off|Звуки вкл. / выкл.
Quit HoverDock|Выйти из HoverDock
Home|Главная
Voice|Голос
Everyday|Повседневное
Music|Музыка
Tasks|Задачи
Clipboard|Буфер обмена
Shelf|Полка
Launcher|Запуск
Clips|Клипы
System|Система
Monitor|Мониторинг
Processes|Процессы
Optimize|Оптимизация
Fan & Power|Вентилятор и питание
AI & Developer|ИИ и разработка
Personalise|Персонализация
Wallpaper|Обои
Wallpapers|Коллекция обоев
Theme|Тема
Live activity|Живая активность
Workspaces|Рабочие пространства
Workspace|Пространство
Productivity|Продуктивность
Assistants|Ассистенты
Appearance|Внешний вид
Taskbar|Панель задач
Settings|Настройки
About|О программе
Open island|Открыть остров
Space|Пробел
Palette|Палитра
Ready when you are|Начните, когда будете готовы
Start|Старт
Open|Открыть
Up next|Далее
All tasks|Все задачи
Recent activity|Недавняя активность
Nothing yet. Click the dot at the top of your screen to start.|Пока пусто. Нажмите на точку вверху экрана, чтобы начать.
Whatever is playing in Spotify, or in any app that uses the Windows media controls.|Всё, что играет в Spotify или в любом приложении с поддержкой мультимедийных кнопок Windows.
Whatever is playing in Spotify or Apple Music.|Всё, что играет в Spotify или Apple Music.
Synced lyrics|Синхронный текст песен
Priorities, due dates, a board and a calendar. Everything stays on this PC.|Приоритеты, сроки, доска и календарь. Всё остаётся на этом ПК.
Pomodoro sessions, timers and a stopwatch. The countdown lives in the notch while you work.|Сеансы Pomodoro, таймеры и секундомер. Пока вы работаете, отсчёт виден в вырезе.
Pomodoro settings|Настройки Pomodoro
min|мин
Short break|Короткий перерыв
Long break|Длинный перерыв
Long break every|Длинный перерыв каждые
sessions|сеансов
Start the next phase automatically|Начинать следующий этап автоматически
Everything you copy, searchable. Click to copy again, pin what matters.|Всё, что вы копируете, с поиском. Нажмите, чтобы скопировать снова, и закрепите важное.
opens it in the notch.|открывает это в вырезе.
Drag files onto the notch to park them. Drag them back out, open them, or send them to your phone with a QR code.|Перетащите файлы на вырез, чтобы отложить их. Затем вытащите обратно, откройте или отправьте на телефон по QR-коду.
Your first three pinned apps appear on the quick wheel. The first six commands are pinned to the island’s home.|Первые три закреплённых приложения видны на быстром колесе. Первые шесть команд закрепляются на главной странице острова.
Reset commands|Сбросить команды
+ New command|+ Новая команда
Commands|Команды
Talk to your PC. Open apps, control music, add tasks, set reminders, change the wallpaper, or dictate text into any app. Turkish, English or any language you speak.|Говорите с компьютером. Открывайте приложения, управляйте музыкой, добавляйте задачи и напоминания, меняйте обои или диктуйте текст в любое приложение. По-турецки, по-английски или на любом вашем языке.
Talk to your PC|Поговорите с компьютером
Command|Команда
Dictate|Диктовка
Press the shortcut, say what you need, then pause.|Нажмите сочетание клавиш, скажите, что нужно, и сделайте паузу.
Voice chat|Голосовой чат
Give a command|Дать команду
Connect an AI|Подключить ИИ
your voice goes only to the AI you choose, with your own key|ваш голос получает только выбранный вами ИИ, с вашим ключом
01 · Make|01 · Создайте
Get a free key|Получить бесплатный ключ
Google AI Studio gives you a Gemini key in a minute. No card needed.|Google AI Studio выдаст ключ Gemini за минуту. Карта не нужна.
02 · Paste|02 · Вставьте
Add it once|Добавьте один раз
It is encrypted and stored only on this PC.|Ключ шифруется и хранится только на этом ПК.
It is stored only on this Mac, in a file only your account can read.|Ключ хранится только на этом Mac, в файле, доступном лишь вашей учётной записи.
03 · Talk|03 · Говорите
Start talking|Начать разговор
Everyday use stays within Google's free tier.|Обычное использование укладывается в бесплатный лимит Google.
Voice commands|Голосовые команды
Turn the voice shortcuts on or off|Включить или отключить голосовые сочетания клавиш
Speak replies|Озвучивать ответы
Answer commands out loud too (conversations are always spoken)|Отвечать вслух и на команды (в разговоре ответы всегда озвучиваются)
Conversation mode|Режим разговора
The command shortcut starts a chat: HoverDock answers out loud and keeps listening until you say goodbye|Сочетание для команд начинает разговор: HoverDock отвечает вслух и слушает, пока вы не попрощаетесь
Assistant voice|Голос ассистента
Made by your AI, so it sounds natural in any language|Создаётся вашим ИИ, поэтому звучит естественно на любом языке
Hear it|Прослушать
Command shortcut|Сочетание для команд
Ask a question or tell HoverDock what to do|Задайте вопрос или скажите HoverDock, что сделать
Dictation shortcut|Сочетание для диктовки
Speak freely; clean text is typed where your cursor is|Говорите свободно, чистый текст появится там, где стоит курсор
Things to say|Что можно сказать
Save the last moments with one key, or record your screen. Clips stay on this PC. Copy them into a chat, drag them anywhere, or send them to your phone.|Сохраняйте последние моменты одной клавишей или записывайте экран. Клипы остаются на этом ПК. Копируйте их в чат, перетаскивайте куда угодно или отправляйте на телефон.
Open folder|Открыть папку
Instant Replay|Мгновенный повтор
Off|Выкл.
Keeps the last|Хранит в фоне последние
{#} seconds|{1} с
of your screen in the background. Press|записи экрана. Нажмите
after something great happens and it's saved as a clip.|после яркого момента, и он сохранится как клип.
Save clip now|Сохранить клип
Record|Запись
Ready|Готов
Records your screen with sound until you stop. Press|Записывает экран со звуком, пока вы не остановите. Нажмите
to start and stop from anywhere, even in a game.|чтобы начать и остановить запись откуда угодно, даже из игры.
Start recording|Начать запись
Your clips|Ваши клипы
Capture settings|Настройки записи
Instant Replay length|Длина мгновенного повтора
How much is kept and saved when you press the shortcut|Сколько хранить и сохранять при нажатии сочетания клавиш
{#} min|{1} мин
Frame rate|Частота кадров
60 FPS is smoother for games, 30 FPS makes smaller files|60 FPS плавнее в играх, 30 FPS даёт файлы меньше
Quality|Качество
Encoded on your graphics card when possible, so games keep their frame rate|По возможности кодируется на видеокарте, чтобы в играх не падала частота кадров
High|Высокое
Balanced|Среднее
Small files|Малый размер
Record PC sound|Записывать звук ПК
Games, music, calls: everything you hear|Игры, музыка, звонки: всё, что вы слышите
Microphone|Микрофон
Add your voice to clips and recordings|Добавлять ваш голос в клипы и записи
Show the mouse pointer|Показывать указатель мыши
Include the cursor in clips|Включать курсор в клипы
Save clip shortcut|Сочетание для сохранения клипа
Saves the Instant Replay|Сохраняет мгновенный повтор
Record shortcut|Сочетание для записи
Starts and stops a recording|Начинает и останавливает запись
Save to|Сохранять в
Change…|Изменить…
Copy|Копировать
To phone|На телефон
Show|Показать
Close|Закрыть
Done|Готово
Live hardware usage, updated every second.|Загрузка оборудования в реальном времени, обновляется каждую секунду.
Running apps and processes. Click “End task” twice to close one.|Запущенные приложения и процессы. Нажмите «Снять задачу» дважды, чтобы закрыть.
Windows Task Manager|Диспетчер задач Windows
Activity Monitor|Мониторинг системы
Pick a wallpaper for your desktop, or add your own pictures. They are also one scroll away in the island's Wallpaper tab.|Выберите обои для рабочего стола или добавьте свои картинки. Они также под рукой на вкладке «Обои» в острове.
Clear out junk, free up memory and choose what starts with your PC. Nothing here needs administrator rights, and files that are in use are always skipped.|Удаляйте мусор, освобождайте память и выбирайте, что запускается вместе с ПК. Права администратора не нужны, занятые файлы всегда пропускаются.
Scan again|Сканировать снова
Give your PC a quick tune-up|Быстрое обслуживание ПК
Removes temporary files and crash reports, frees memory and refreshes DNS. Your files are not touched.|Удаляет временные файлы и отчёты о сбоях, освобождает память и обновляет DNS. Ваши файлы не затрагиваются.
Optimize now|Оптимизировать
Junk files|Мусорные файлы
Scanning…|Сканирование…
Clean selected|Очистить выбранное
Memory|Память
in use|занято
Free up memory|Освободить память
Refresh DNS|Обновить DNS
Tidy the desktop|Прибрать рабочий стол
Startup apps|Автозагрузка
What opens when you sign in. Fewer apps, faster start.|Что открывается при входе в систему. Меньше приложений, быстрее запуск.
Reading startup apps…|Чтение списка автозагрузки…
Give the Windows taskbar the island look: soft floating pills around your apps and the tray, with the desktop showing in between. Everything on it keeps working, and turning it off brings the normal taskbar back.|Придайте панели задач Windows вид островов: мягкие парящие капсулы вокруг приложений и трея, а между ними виден рабочий стол. Всё на ней продолжает работать, а после отключения возвращается обычная панель задач.
Companion bar|Панель-компаньон
Centered window groups, scroll for app volume, music and desktop switching|Группы окон по центру, прокрутка для громкости приложения, музыки и смены рабочих столов
Smart opacity|Умная прозрачность
Solid over maximized windows, translucent over the desktop|Непрозрачная над развёрнутыми окнами, полупрозрачная над рабочим столом
Auto-hide|Автоскрытие
Move to the lower screen edge to reveal the companion|Подведите курсор к нижнему краю экрана, чтобы показать панель
Presets|Наборы настроек
Choose a shape, then turn on Island taskbar.|Выберите форму, затем включите островную панель задач.
Orbit|Орбита
Compact|Компактная
Float|Парящая
Timer progress|Ход таймера
Show focus progress on the HoverDock taskbar button, even when minimized.|Показывать ход фокуса на кнопке HoverDock в панели задач, даже если окно свёрнуто.
Tray shortcut|Значок в трее
Left-click the tray icon for the quick wheel. Right-click for the full menu.|Щёлкните значок в трее левой кнопкой для быстрого колеса. Правой кнопкой открывается всё меню.
Island taskbar|Островная панель задач
Style|Стиль
Island makes a pill for each group of buttons. Floating keeps one long pill.|«Острова» делают капсулу для каждой группы кнопок. «Парящая» оставляет одну длинную капсулу.
Island|Остров
Floating|Плавающая
Space around|Отступы
The gap above and below the pills|Зазор над и под капсулами
Corners|Углы
Fully round, or a softer square|Полностью круглые или мягкий квадрат
Round|Круглые
Soft|Мягкие
Square|Квадратные
Works on Windows 10 and 11. The shape follows your taskbar as apps open and close.|Работает в Windows 10 и 11. Форма повторяет панель задач по мере открытия и закрытия приложений.
Profiles tuned for this PC: quieter fans when you work, full speed when you play.|Профили под этот ПК: тише вентиляторы в работе, полная скорость в играх.
Refresh|Обновить
Reading your hardware…|Чтение сведений об оборудовании…
Silent|Тихий
Lower clocks and passive cooling. The CPU slows down before the fans speed up.|Низкие частоты и пассивное охлаждение. Процессор замедляется раньше, чем разгоняются вентиляторы.
Best for work, browsing and night time|Для работы, интернета и ночного времени
Windows' default. Full speed when needed, fans ramp up gradually.|Стандарт Windows. Полная скорость при необходимости, вентиляторы разгоняются постепенно.
Best for everyday use|Для повседневной работы
Performance|Производительность
Maximum clocks and active cooling. Fans spin up early to keep everything cool.|Максимальные частоты и активное охлаждение. Вентиляторы включаются заранее, чтобы всё оставалось холодным.
Best for games, rendering and builds|Для игр, рендеринга и сборок
Auto|Авто
Silent on battery, Balanced when plugged in, Performance while a game runs full screen.|Тихий от батареи, Сбалансированный от сети, Производительность во время полноэкранной игры.
Fan curves|Кривые вентиляторов
Restore Windows defaults|Вернуть настройки Windows
Changes the active power plan only. No administrator rights needed, nothing is installed.|Меняет только активную схему питания. Права администратора не нужны, ничего не устанавливается.
Connect the AI you actually use: Claude Code, Codex, Gemini CLI, Aider, Copilot, a local model or your own command. Nothing here is required.|Подключите ИИ, которым вы пользуетесь: Claude Code, Codex, Gemini CLI, Aider, Copilot, локальную модель или свою команду. Ничего из этого не обязательно.
AI agents|ИИ-агенты
Add the ones you use. They appear in the launcher, the palette and the island's Home.|Добавьте те, что используете. Они появятся в «Запуске», палитре и на главной странице острова.
Notifications from your AI|Уведомления от вашего ИИ
Get a notch alert when your agent finishes or needs you, with a button that jumps back to its terminal. Pick your tool:|Получайте уведомление в вырезе, когда агент закончил или ждёт вас, с кнопкой возврата в терминал. Выберите инструмент:
Terminal sessions|Сеансы терминала
Notify me when anything started from HoverDock finishes. Works with any command line tool, nothing to set up|Уведомлять, когда завершается что-то запущенное из HoverDock. Работает с любой консольной программой, настройка не нужна
Claude Code usage|Использование Claude Code
from local transcripts in ~/.claude|из локальных журналов в ~/.claude
AI usage|Использование ИИ
Token usage shows up here for tools that keep local transcripts HoverDock can read. Today that's Claude Code; if you don't use it, there's nothing to set up.|Здесь показан расход токенов для инструментов с локальными журналами, которые HoverDock может читать. Сейчас это Claude Code. Если вы им не пользуетесь, настраивать нечего.
Listening ports|Прослушиваемые порты
Pick a preset, build your own, or load a theme file.|Выберите набор, создайте свой или загрузите файл темы.
Import|Импорт
Export|Экспорт
Good evening!|Добрый вечер!
Good evening|Добрый вечер
Good morning|Доброе утро
Good afternoon|Добрый день
Good night|Доброй ночи
Hello!|Здравствуйте!
Live preview of your island|Предпросмотр вашего острова
Background|Фон
What fills the open island|Чем заполнен открытый остров
Solid|Сплошной
Theme lights|Огни темы
Image|Изображение
Colour|Цвет
Base colour of the island|Основной цвет острова
Opacity|Непрозрачность
Adjust the closed notch. Open panels stay opaque.|Настройка закрытого выреза. Открытые панели остаются непрозрачными.
Top glow|Свечение сверху
The soft light at the top of the island|Мягкий свет в верхней части острова
Accent|Акцент
Custom|Свой
Glow strength|Яркость свечения
From a hint to a halo|От лёгкого намёка до ореола
Island image|Картинка острова
Your own picture behind the island|Ваше изображение позади острова
Remove|Убрать
Choose image|Выбрать картинку
Image dimming|Затемнение картинки
Keeps the island readable|Сохраняет читаемость острова
Image blur|Размытие картинки
Frosted look|Матовый вид
Custom theme|Своя тема
Base|Основа
Light 1|Свет 1
Light 2|Свет 2
Light 3|Свет 3
Animated background|Анимированный фон
The lights slowly drift and breathe|Огни медленно плывут и дышат
Animation speed|Скорость анимации
Slow ↔ fast|Медленно ↔ быстро
Glass notch|Стеклянный вырез
A translucent, frosted island instead of solid black|Полупрозрачный матовый остров вместо чёрного
Background image|Фоновая картинка
Use your own wallpaper (PNG, JPG, WEBP, GIF)|Используйте свои обои (PNG, JPG, WEBP, GIF)
Keeps text readable|Текст остаётся читаемым
Frosted glass effect|Эффект матового стекла
Make HoverDock yours.|Настройте HoverDock под себя.
General|Общие
Language|Язык
Automatic follows your system|«Автоматически» берёт язык системы
Automatic|Автоматически
Tab for quick wheel|Tab для быстрого колеса
Inside HoverDock, outside text fields. Use Ctrl + Alt + Q from any app on Windows.|Внутри HoverDock, вне текстовых полей. В Windows из любого приложения используйте Ctrl + Alt + Q.
Inside HoverDock, outside text fields. Use Control + Option + Q from any app.|Внутри HoverDock, вне текстовых полей. Из любого приложения используйте Control + Option + Q.
Start with Windows|Запускать вместе с Windows
Start at login|Запускать при входе
Run quietly in the background after you sign in|Тихо работает в фоне после входа в систему
Sounds|Звуки
Open, close and notification sounds|Звуки открытия, закрытия и уведомлений
Sound volume|Громкость звуков
How loud HoverDock's own sounds are|Насколько громко звучит сам HoverDock
Test|Проверить
Stop the PC and screen from going to sleep|Не позволяет компьютеру и экрану засыпать
Stop the Mac and screen from going to sleep|Не позволяет Mac и экрану засыпать
Working folder|Рабочая папка
Commands open here (for example your projects folder)|Команды открываются здесь (например, в папке проектов)
Smoothness|Плавность
Auto picks Light on modest PCs|«Авто» выбирает «Лёгкий» на слабых компьютерах
Smooth|Плавный
Light|Лёгкий
Use the graphics card|Использовать видеокарту
Turn off if your PC freezes or flickers with HoverDock. Takes effect after a restart.|Отключите, если с HoverDock компьютер зависает или мерцает. Вступит в силу после перезапуска.
Restart HoverDock|Перезапустить HoverDock
To apply the graphics change|Чтобы применить настройку графики
Restart now|Перезапустить сейчас
Notch|Вырез
Hide during full-screen apps|Скрывать в полноэкранных приложениях
Games, videos and presentations get the whole screen. The shortcut still opens the island.|Игры, видео и презентации получают весь экран. Сочетание клавиш всё равно открывает остров.
Open on hover|Открывать при наведении
Open the island by resting the cursor on the dot, no click needed|Остров открывается, если задержать курсор на точке, без щелчка
Show what's playing|Показывать, что играет
Turn the dot into a live music bar while something plays|Превращать точку в живую музыкальную полосу во время воспроизведения
Hover to peek|Предпросмотр при наведении
Hovering the music bar shows the song and controls|При наведении на музыкальную полосу видны песня и кнопки
Task badge|Счётчик задач
Show how many tasks are due today next to the dot|Показывать рядом с точкой, сколько задач на сегодня
Size|Размер
How big the open island is|Насколько велик открытый остров
Regular|Обычный
How fast the island morphs|Как быстро остров меняет форму
Relaxed|Спокойная
Normal|Нормальная
Snappy|Резвая
Island tabs|Вкладки острова
Choose the tabs in the open island and their order. Keep at least one tab. The logo always opens Home.|Выберите вкладки открытого острова и их порядок. Оставьте хотя бы одну. Логотип всегда открывает главную страницу.
Notch position|Положение выреза
Drag the notch left or right to move it. Reset puts it back in the middle.|Перетащите вырез влево или вправо. Сброс вернёт его в центр.
Reset position|Сбросить положение
Indicators|Индикаторы
A short indicator in the notch when you press them|Короткий индикатор в вырезе при их нажатии
A short indicator in the notch when you press it|Короткий индикатор в вырезе при её нажатии
Volume HUD|Индикатор громкости
Show the volume level in the notch when it changes|Показывать уровень громкости в вырезе при изменении
Brightness HUD|Индикатор яркости
Show the brightness of a built-in screen in the notch when it changes|Показывать яркость встроенного экрана в вырезе при изменении
App notifications|Уведомления приложений
Show Windows notifications in the island|Показывать уведомления Windows в острове
Messages and mail from other apps appear in the notch. Click Open to go to the app. Nothing is saved or sent.|Сообщения и письма из других приложений появляются в вырезе. Нажмите «Открыть», чтобы перейти в приложение. Ничего не сохраняется и не отправляется.
Windows blocked this. Turn on notification access for HoverDock in the window that opened, then try again.|Windows заблокировала доступ. Включите доступ к уведомлениям для HoverDock в открывшемся окне и повторите.
Windows does not offer notification access on this computer.|Windows не предоставляет доступ к уведомлениям на этом компьютере.
Show message text|Показывать текст сообщения
Turn off to see only which app sent it|Отключите, чтобы видеть только приложение-отправитель
Muted apps|Отключённые приложения
Click one to show it again|Нажмите, чтобы снова показывать
Clipboard history|Журнал буфера обмена
Remember what you copy|Запоминать то, что вы копируете
Keep history after restart|Сохранять журнал после перезапуска
Off by default. Only pinned items survive a restart|По умолчанию выключено. Перезапуск переживают только закреплённые элементы
Clean links|Чистые ссылки
Strip tracking parameters (utm_, fbclid, si…) from copied links|Убирать параметры отслеживания (utm_, fbclid, si…) из скопированных ссылок
Weather|Погода
Show weather|Показывать погоду
Free forecast from Open-Meteo, no account needed|Бесплатный прогноз от Open-Meteo, без учётной записи
City|Город
Not set|Не задан
Not set yet|Пока не задан
Search a city…|Найти город…
Units|Единицы
Temperature unit|Единица температуры
Shortcuts|Сочетания клавиш
Open / close the island|Открыть / закрыть остров
Command palette|Палитра команд
Command Palette|Палитра команд
Copy text from the screen|Копировать текст с экрана
Switch tabs in the island|Переключать вкладки в острове
or scroll|или прокрутка
Updates|Обновления
Checks for new versions in the background|Проверяет новые версии в фоне
What's new|Что нового
Check now|Проверить сейчас
Restart & update|Перезапустить и обновить
Install updates automatically|Устанавливать обновления автоматически
Downloads quietly in the background and installs the next time HoverDock starts|Тихо скачивает в фоне и устанавливает при следующем запуске HoverDock
Data|Данные
Data folder|Папка данных
Settings, tasks, shelf and themes are stored only on this PC|Настройки, задачи, полка и темы хранятся только на этом ПК
Settings, tasks, shelf and themes are stored only on this Mac|Настройки, задачи, полка и темы хранятся только на этом Mac
Backup|Резервная копия
Settings, commands, tasks, pinned apps and prompter text. API keys, calendar links and clipboard history are left out. Import replaces your current settings and restarts HoverDock.|Настройки, команды, задачи, закреплённые приложения и текст суфлёра. Ключи API, ссылки на календари и журнал буфера обмена не входят. Импорт заменит текущие настройки и перезапустит HoverDock.
Settings saved|Настройки сохранены
Version|Версия
A notch for your desktop. It lives quietly at the top of your screen and opens into music, tasks, a focus timer, your clipboard, a file shelf, an app launcher and a system monitor.|Вырез для вашего рабочего стола. Он тихо живёт вверху экрана и раскрывается в музыку, задачи, таймер фокуса, буфер обмена, полку для файлов, запуск приложений и системный монитор.
What's new in this version|Что нового в этой версии
Ctrl + Alt + Space → Island|Ctrl + Alt + Пробел → Остров
Ctrl + Alt + K → Palette|Ctrl + Alt + K → Палитра
Ctrl + Alt + V → Clipboard|Ctrl + Alt + V → Буфер обмена
Drag files onto the notch → Shelf|Перетащить файлы на вырез → Полка
Tab → Quick wheel|Tab → Быстрое колесо
Choose which signals reach your island. History stays in memory until you quit.|Выберите, какие сигналы попадают на остров. Журнал хранится в памяти, пока вы не выйдете.
Native compact mode · restart required|Компактный режим · нужен перезапуск
Use a minimal island and text wheel. Click to open full pages. Drag files via Shelf.|Минимальный остров и текстовое колесо. Нажмите, чтобы открыть полные страницы. Файлы перетаскивайте через «Полку».
Power|Питание
Low battery and charger changes|Низкий заряд и подключение зарядки
Connected devices and battery where available|Подключённые устройства и их заряд, если доступен
Active apps on the default input device|Приложения, использующие устройство ввода по умолчанию
Downloads|Загрузки
Watch temporary files in Downloads for size and speed|Следить за размером и скоростью временных файлов в «Загрузках»
Send track title and artist to LRCLIB when music plays|Отправлять название трека и исполнителя в LRCLIB во время музыки
Developer status|Статус разработки
Git in your work folder and today’s latest local Codex session|Git в рабочей папке и последний сегодняшний локальный сеанс Codex
Active display|Активный экран
Follow the foreground window|Следовать за активным окном
Game mode|Игровой режим
Slow background checks and pause motion in full screen|Реже фоновые проверки и без анимаций в полноэкранном режиме
Quiet mode|Тихий режим
Keep HoverDock notifications in history only|Уведомления HoverDock только в журнал
Launch a setup, switch between windows or process a file from your shelf.|Запустите набор приложений, переключайтесь между окнами или обработайте файл с полки.
Window Pocket|Карман окон
Drag a window to the top center and release to minimize it. Restore it here.|Перетащите окно к верхнему центру и отпустите, чтобы свернуть. Вернуть его можно здесь.
Select any area. Windows reads the text on this computer and copies it.|Выделите любую область. Windows распознает текст на этом компьютере и скопирует его.
Select area|Выделить область
Drag to reorder the eight slots. Use Ctrl + Alt + Q or Tab inside HoverDock.|Перетаскивайте, чтобы упорядочить восемь ячеек. Используйте Ctrl + Alt + Q или Tab внутри HoverDock.
Drag to reorder the eight slots. Use Control + Option + Q or Tab inside HoverDock.|Перетаскивайте, чтобы упорядочить восемь ячеек. Используйте Control + Option + Q или Tab внутри HoverDock.
Release to select|Отпустите для выбора
Hold the shortcut, point at a sector and release Q|Удерживайте сочетание, наведите на сектор и отпустите Q
Mouse side button|Боковая кнопка мыши
Use XButton1. The original mouse action can still fire.|Использует XButton1. Обычное действие этой кнопки может срабатывать тоже.
Diameter (%)|Диаметр (%)
Opacity (%)|Непрозрачность (%)
Entry time (ms)|Время появления (мс)
New command|Новая команда
Name|Название
My AI agent|Мой ИИ-агент
Icon|Значок
Command (cmd)|Команда (cmd)
Command (shell)|Команда (оболочка)
Run as|Способ запуска
New terminal window|В новом окне терминала
In the background|В фоне
Cancel|Отмена
Save|Сохранить
Quit HoverDock?|Выйти из HoverDock?
The notch and its shortcuts will stop until you open HoverDock again.|Вырез и его сочетания клавиш не будут работать, пока вы снова не откроете HoverDock.
Quit|Выйти
Minimise|Свернуть
Hide (HoverDock keeps running)|Скрыть (HoverDock продолжит работу)
Previous|Назад
Play / Pause|Воспроизведение / пауза
Next|Вперёд
Working|В работе
Working…|Работает…
Click to stop and save|Нажмите, чтобы остановить и сохранить
Listening…|Слушаю…
On|Вкл.
Drop to add to your shelf|Отпустите, чтобы добавить на полку
Files stay where they are. The shelf only keeps a link.|Файлы остаются на месте. Полка хранит только ссылку.
Allow|Разрешить
Deny|Отклонить
Answer in terminal|В терминале
Claude Code wants to use {}|Claude Code хочет использовать {=1}
{#} of {#}|{1} из {2}
Scroll to the end first|Прокрутите до конца
Claude Code needs your permission|Claude Code нужно ваше разрешение
Review|Проверить запрос
Edit tabs|Изменить вкладки
Microphone in use|Микрофон используется
Unmute system audio|Включить системный звук
Assistant|Ассистент
Command palette (Ctrl+Alt+K)|Палитра команд (Ctrl+Alt+K)
More controls|Другие элементы управления
Close (Esc)|Закрыть (Esc)
Talk to HoverDock|Поговорить с HoverDock
Open HoverDock|Открыть HoverDock
Reset|Сбросить
Home widgets|Виджеты главной
Left widget|Левый виджет
Right widget|Правый виджет
Back|Вернуться
Files added to Shelf|Файлы добавлены на полку
Start a session|Начать сеанс
Dock apps|Приложения Dock
Mute|Выключить звук
Idle|Простой
No edits yet|Изменений пока нет
Lock|Блокировать
Sleep|Сон
Restart|Перезагрузить
Shut down|Выключить
Ports|Порты
HoverDock · Quick wheel|HoverDock · Быстрое колесо
Actions|Действия
Play or pause|Воспроизвести или приостановить
Toggle mute|Звук вкл. / выкл.
Open music|Открыть музыку
Quick note|Быстрая заметка
Write something…|Напишите что-нибудь…
Note|Заметка
Tasks · Notes|Задачи · Заметки
Save ↵|Сохранить ↵
tidied|убрано
What's new in HoverDock|Что нового в HoverDock
Full changelog|Все изменения
Got it|Понятно
Previous versions|Прошлые версии
Drag over the text you want to copy. Esc cancels.|Выделите мышью текст для копирования. Esc отменяет.
Prompter text|Текст суфлёра
Add your text in HoverDock, Workspaces, Prompter.|Добавьте текст в HoverDock: «Рабочие пространства», «Суфлёр».
Play or pause (Space)|Пуск или пауза (Пробел)
Back to the start|В начало
Slower|Медленнее
Faster|Быстрее
Drag to move|Перетащите, чтобы переместить
Open prompter|Открыть суфлёр
Paste what you want to say|Вставьте то, что хотите сказать
Speed|Скорость
Text size|Размер текста
Hide from screen sharing|Скрывать при показе экрана
Only you see the prompter in calls and recordings|В звонках и записях суфлёр видите только вы
Space plays and pauses. Arrow keys change the speed. Esc closes.|Пробел запускает и ставит на паузу. Стрелки меняют скорость. Esc закрывает.
AI limits|Лимиты ИИ
5 hours|5 часов
{#}% left|Осталось {1}%
{}: {}% left|{1}: осталось {2}%
Resets in {}|Сброс через {1}
{#}d {#}h|{1} д {2} ч
{#}h {#}m|{1} ч {2} мин
{#}m|{1} мин
Not started|Не начато
Limits appear here after Codex runs on this computer, or after you turn on Claude limits below.|Лимиты появятся здесь после работы Codex на этом компьютере или после включения лимитов Claude ниже.
Read from local files on this computer. Updated when the tools are used.|Читается из локальных файлов на этом компьютере. Обновляется по мере работы инструментов.
Live calendars|Онлайн-календари
Paste a secret iCal link|Вставьте секретную ссылку iCal
iCal link|Ссылка iCal
Add calendar|Добавить календарь
Google Calendar: Settings, your calendar, Secret address in iCal format. Outlook: Settings, Shared calendars, Publish, ICS. Anyone with the link can read the calendar, so HoverDock stores it with your API keys.|Google Календарь: «Настройки», ваш календарь, «Секретный адрес в формате iCal». Outlook: «Параметры», «Общие календари», «Опубликовать», ICS. Любой, у кого есть ссылка, может читать календарь, поэтому HoverDock хранит её вместе с вашими ключами API.
Connected|Подключено
Join|Присоединиться
Nothing in the next two weeks.|В ближайшие две недели ничего нет.
Paste the full iCal link|Вставьте ссылку iCal целиком
The link must start with https://|Ссылка должна начинаться с https://
Could not connect|Не удалось подключиться
Could not reach the calendar|Не удалось связаться с календарём
The calendar answered {}|Календарь ответил: {1}
This calendar is too large|Этот календарь слишком большой
This link is not an iCal calendar|Эта ссылка не ведёт на календарь iCal
Remove a calendar first|Сначала удалите один из календарей
Meeting|Встреча
Answer permission requests in the island|Отвечать на запросы разрешений в острове
Read the command, then allow or deny it. Without an answer in one minute, Claude Code asks in the terminal.|Прочтите команду, затем разрешите или отклоните. Если не ответить за минуту, Claude Code спросит в терминале.
Show my Claude limits|Показывать мои лимиты Claude
Runs in front of your status line and keeps it as it is. Needs a Pro or Max plan.|Работает перед вашей строкой состояния и не меняет её. Нужен тариф Pro или Max.
This status line type is not supported|Этот тип строки состояния не поддерживается
Could not read ~/.claude/settings.json|Не удалось прочитать ~/.claude/settings.json
This is not a HoverDock backup|Это не резервная копия HoverDock
This backup is damaged|Эта резервная копия повреждена
Seek|Перемотка
Ready to listen?|Готовы слушать?
Play music in Spotify or another media app.|Включите музыку в Spotify или другом медиаприложении.
Open Spotify|Открыть Spotify
System volume|Системная громкость
Mute or unmute system audio|Выключить или включить системный звук
Now playing|Сейчас играет
Pause|Пауза
Play|Воспроизвести
Unknown|Неизвестно
NET UP|ОТДАЧА
NET DOWN|ЗАГРУЗКА
Used|Занято
Free|Свободно
{#} threads · {#}|Потоков: {1} · {2}
{#}% in use|Занято {1}%
3D engine utilisation|Загрузка 3D-движка
{#} used · {#} free|{1} занято · {2} свободно
Peak {#}|Пик {1}
Search processes…|Поиск процессов…
Apps|Приложения
All|Все
Process|Процесс
Loading processes…|Загрузка процессов…
End task|Снять задачу
Sure?|Точно?
System process|Системный процесс
Background process|Фоновый процесс
System process, cannot be ended|Системный процесс, завершить нельзя
End every {} process|Завершить все процессы {=1}
No matching processes|Подходящих процессов нет
{#} processes · {#} apps|Процессов: {1} · приложений: {2}
just now|только что
{#}m ago|{1} мин назад
{#}h ago|{1} ч назад
{#}d ago|{1} дн. назад
January|Январь
February|Февраль
March|Март
April|Апрель
May|Май
June|Июнь
July|Июль
August|Август
September|Сентябрь
October|Октябрь
November|Ноябрь
December|Декабрь
January {#}|Январь {1}
February {#}|Февраль {1}
March {#}|Март {1}
April {#}|Апрель {1}
May {#}|Май {1}
June {#}|Июнь {1}
July {#}|Июль {1}
August {#}|Август {1}
September {#}|Сентябрь {1}
October {#}|Октябрь {1}
November {#}|Ноябрь {1}
December {#}|Декабрь {1}
Mon|Пн
Tue|Вт
Wed|Ср
Thu|Чт
Fri|Пт
Sat|Сб
Sun|Вс
Today|Сегодня
Tomorrow|Завтра
Yesterday|Вчера
No priority|Без приоритета
Low|Низкий
Medium|Средний
Add a task… try “Ship v2 !high tomorrow”|Добавьте задачу… например «Выпустить v2 !высокий завтра»
Priority|Приоритет
Due date|Срок
Remove completed tasks|Удалить выполненные задачи
List|Список
Board|Доска
Calendar|Календарь
Upcoming|Предстоящие
Overdue|Просрочено
Clear done|Очистить готовые
Notes|Заметки
Priority: {}|Приоритет: {1}
Double-click to rename|Дважды щёлкните, чтобы переименовать
Change priority|Изменить приоритет
Delete|Удалить
Mark as not done|Отметить как невыполненную
Complete|Выполнить
In progress|В процессе
Focus on this task|Сфокусироваться на задаче
Nothing completed yet|Выполненных пока нет
All clear|Всё сделано
Completed tasks show up here.|Здесь появятся выполненные задачи.
Add a task above. Press Enter to save.|Добавьте задачу выше. Нажмите Enter, чтобы сохранить.
To do|К выполнению
Doing|Выполняется
Drop tasks here|Перетащите задачи сюда
Month|Месяц
Week|Неделя
Nothing due. Type above to add a task for this day.|На этот день задач нет. Напишите выше, чтобы добавить.
Quick notes. Saved as you type.|Быстрые заметки. Сохраняются по мере ввода.
Saved|Сохранено
Saving…|Сохранение…
{#} due today|Задач на сегодня: {1}
Skip to the next phase|Перейти к следующему этапу
Stop|Стоп
Timer|Таймер
Stopwatch|Секундомер
No task|Без задачи
{#} min focused today|Сегодня в фокусе: {1} мин
min focused today|мин в фокусе сегодня
Focusing|Фокусировка
On a break|Перерыв идёт
Break|Перерыв
Resume|Продолжить
Add files|Добавить файлы
Clear|Очистить
Drop files here|Перетащите файлы сюда
Drag anything onto the notch to keep it close. Drag it back out when you need it.|Перетащите что угодно на вырез, чтобы держать под рукой. Вытащите обратно, когда понадобится.
Show in folder|Показать в папке
Remove from shelf|Убрать с полки
Folder|Папка
Missing|Не найден
Send to phone (QR)|Отправить на телефон (QR)
Could not share|Не удалось поделиться
Scan with your phone's camera. Your phone must be on the same Wi-Fi. The link works for {} minutes.|Отсканируйте камерой телефона. Телефон должен быть в той же сети Wi-Fi. Ссылка действует {1} мин.
Search clipboard…|Поиск в буфере обмена…
Pause recording|Приостановить запоминание
Resume recording|Возобновить запоминание
Clear history (keeps pinned)|Очистить журнал (закреплённые останутся)
Recording is paused. New copies are not saved.|Запоминание приостановлено. Новые копии не сохраняются.
No matches|Совпадений нет
Nothing copied yet|Пока ничего не скопировано
Try a different search.|Попробуйте другой запрос.
Everything you copy appears here. Click an item to copy it again.|Здесь появляется всё, что вы копируете. Нажмите на элемент, чтобы скопировать его снова.
Copied|Скопировано
pinned|закреплено
Unpin|Открепить
Pin|Закрепить
Search installed apps…|Поиск установленных приложений…
Links|Ссылки
Sites you open all the time|Сайты, которые вы открываете постоянно
Drop an .exe or shortcut here to pin it|Перетащите сюда .exe или ярлык, чтобы закрепить
Add app|Добавить приложение
Browse…|Обзор…
Add|Добавить
Run in a terminal or in the background|Запуск в терминале или в фоне
Finding installed apps…|Поиск приложений на компьютере…
No apps match “{}”. Use Browse… to pick any program.|Нет приложений по запросу «{=1}». Нажмите «Обзор…», чтобы выбрать любую программу.
Add {#} apps|Добавить приложения: {1}
Applications|Программы
Drop a shortcut to pin|Перетащите ярлык, чтобы закрепить
Quick links|Быстрые ссылки
Add link|Добавить ссылку
Search apps, links and commands|Поиск приложений, ссылок и команд
Clear search|Очистить поиск
No matches. Try another name.|Совпадений нет. Попробуйте другое название.
Show less|Свернуть список
View all ({#})|Показать все ({1})
Hide|Скрыть
Show {#} hidden|Показать скрытые: {1}
background|фон
terminal|терминал
H {#}° L {#}°|Макс. {1}° Мин. {2}°
Weather unavailable|Погода недоступна
Weather unavailable ({})|Погода недоступна ({1})
Check weather settings|Проверьте настройки погоды
Choose your city|Выберите город
Weather settings|Настройки погоды
Set your city in Weather|Укажите город в разделе «Погода»
Feels like {#}°|Ощущается как {1}°
Hide forecast|Скрыть прогноз
Show forecast|Показать прогноз
Clear sky|Ясно
Mostly clear|Преимущественно ясно
Partly cloudy|Переменная облачность
Overcast|Пасмурно
Fog|Туман
Drizzle|Морось
Freezing drizzle|Ледяная морось
Rain|Дождь
Light rain|Небольшой дождь
Heavy rain|Сильный дождь
Freezing rain|Ледяной дождь
Snow|Снег
Light snow|Небольшой снег
Heavy snow|Сильный снег
Snow grains|Снежные зёрна
Showers|Ливни
Rain showers|Ливневый дождь
Heavy showers|Сильные ливни
Snow showers|Снежные заряды
Thunderstorm|Гроза
Reading Claude Code transcripts…|Чтение журналов Claude Code…
No Claude Code data found|Данные Claude Code не найдены
Usage appears here after you use Claude Code on this computer.|Статистика появится после работы с Claude Code на этом компьютере.
Tokens today|Токены за сегодня
{#} responses · {#} session|Ответов: {1} · сеанс: {2}
{#} responses · {#} sessions|Ответов: {1} · сеансов: {2}
{#} responses|Ответов: {1}
Last 5 hours|Последние 5 часов
Input|Вход
Output|Выход
Cache write|Запись в кэш
Cache read|Чтение из кэша
Active: {}|Активно: {1}
No active session|Нет активного сеанса
Mostly {}|В основном {1}
Filter by port or process…|Фильтр по порту или процессу…
Address|Адрес
Loading…|Загрузка…
No listening ports match.|Подходящих прослушиваемых портов нет.
Type a command, app, task or a sum…|Введите команду, приложение, задачу или пример…
navigate|перемещение
run|запустить
Try “25*4”, “10 km to mi”, “!high Call mom tomorrow”|Попробуйте «25*4», «10 km to mi», «!высокий Позвонить маме завтра»
{} · Enter copies the result|{1} · Enter копирует результат
Calculator|Калькулятор
Convert|Конвертировать
Create|Создать
Open app|Открыть приложение
Due {}|Срок: {1}
due {}|срок: {1}
{} priority|Приоритет: {1}
{} priority · due {}|Приоритет: {1} · срок: {2}
Open task|Открыть задачу
Copy again|Скопировать снова
New task|Новая задача
Add task “{}”|Добавить задачу «{=1}»
Run “{}”|Выполнить «{=1}»
In a new terminal|В новом терминале
Search the web for “{}”|Искать в интернете «{=1}»
Opens your browser|Откроет браузер
No results|Ничего не найдено
Surprise me|Удивите меня
Add pictures|Добавить картинки
Recent|Недавние
Built-in|Встроенные
My folder|Моя папка
My pictures|Мои картинки
Painting wallpapers…|Рисуем обои…
{#} picture|Картинок: {1}
{#} pictures|Картинок: {1}
Your pictures go here|Место для ваших картинок
Click Add, or drop pictures right here.|Нажмите «Добавить» или перетащите картинки прямо сюда.
Nothing yet|Пока ничего нет
Wallpapers you use show up here.|Здесь появятся обои, которые вы использовали.
On desktop|На рабочем столе
Default|По умолчанию
Browser|Браузер
Editor|Редактор
Game|Игра
Gaming|Игры
Development|Разработка
Study|Учёба
Streaming|Стриминг
Tools|Инструменты
File shelf|Полка для файлов
Screenshot|Снимок экрана
Caffeine|Кофеин
Now|Сейчас
Developer tools|Инструменты разработчика
Battery|Батарея
Plugged in|Подключено к сети
On battery|От батареи
{#}% · Plugged in|{1}% · От сети
{#}% · On battery|{1}% · От батареи
Low battery|Низкий заряд
Next meeting|Следующая встреча
Enabled activity will appear here.|Здесь появятся включённые виды активности.
Notification history|Журнал уведомлений
No notifications this session.|В этом сеансе уведомлений не было.
Default microphone muted|Микрофон по умолчанию выключен
Default microphone unmuted|Микрофон по умолчанию включён
App volume|Громкость приложений
Mute mic|Выключить микрофон
Unmute mic|Включить микрофон
macOS has no volume control for single apps.|В macOS нет регулировки громкости отдельных приложений.
No audio sessions on the default output.|На выходе по умолчанию нет аудиосеансов.
Launch together|Запустить вместе
Resume notifications|Возобновить уведомления
Enable game mode|Включает игровой режим
Open developer tools|Открывает инструменты разработчика
Start focus and open notes|Запускает фокус и открывает заметки
Silence HoverDock alerts until resumed|Отключает оповещения HoverDock, пока вы их не возобновите
Launch|Запустить
Enter installed app names separated by commas. Each launch uses up to eight apps.|Введите названия установленных приложений через запятую. За один запуск до восьми приложений.
Previous desktop|Предыдущий рабочий стол
Next desktop|Следующий рабочий стол
Refresh windows|Обновить окна
Find a window|Найти окно
All · {#}|Все · {1}
Pocketed · {#}|В кармане · {1}
Pocketed|В кармане
Restore|Вернуть
Pocket|В карман
No matching windows.|Подходящих окон нет.
No pocketed windows.|В кармане окон нет.
No other windows available.|Других окон нет.
Could not load windows. Try Refresh.|Не удалось загрузить окна. Нажмите «Обновить».
File tools|Инструменты для файлов
Add to shelf|Добавить на полку
Shelf & QR|Полка и QR
Drop files onto the island or add them to your shelf.|Перетащите файлы на остров или добавьте их на полку.
Image → WebP|Картинка → WebP
Fit 1280 px · PNG|Вписать в 1280 px · PNG
Extract MP3|Извлечь MP3
Compress MP4|Сжать MP4
ZIP archive|Архив ZIP
Processing…|Обработка…
Created {}|Создан {=1}
Output is saved next to the original and added to the shelf.|Результат сохраняется рядом с оригиналом и добавляется на полку.
Upcoming meetings|Предстоящие встречи
Import .ics|Импорт .ics
Meeting title|Название встречи
Enter a name and future time|Введите название и время в будущем
Local reminders appear five minutes before each meeting.|Локальные напоминания появляются за пять минут до каждой встречи.
{} upcoming events imported · local and UTC dates only|Импортировано предстоящих событий: {1} · только местные даты и UTC
Command · {}|Команда · {=1}
Workspace · {}|Рабочее пространство · {=1}
Macro · {}|Макрос · {=1}
Wheel layout|Раскладка колеса
Starts at twelve o’clock, clockwise. Unedited profiles inherit your default wheel. Default initially follows pinned apps.|Начиная с двенадцати часов, по часовой стрелке. Неизменённые профили наследуют ваше колесо по умолчанию. Оно изначально повторяет закреплённые приложения.
Game processes|Процессы игр
Macro name|Название макроса
Skip|Пропустить
Step {#}|Шаг {1}
Macros|Макросы
+ Step|+ Шаг
Save sequence|Сохранить последовательность
Choose a name and at least one step|Укажите название и хотя бы один шаг
Use a file under 1 MB|Выберите файл меньше 1 МБ
Error: Use a file under 1 MB|Ошибка: выберите файл меньше 1 МБ
Build & commands|Сборка и команды
Edit commands|Изменить команды
Add a build command in Developer tools.|Добавьте команду сборки в инструментах разработчика.
Run|Выполнить
Uses your saved command and work folder. Silent runs report completion in history.|Использует сохранённую команду и рабочую папку. О завершении тихих запусков сообщается в журнале.
Action extensions|Расширения действий
Import JSON|Импорт JSON
Laptop|Ноутбук
Processor|Процессор
{#} cores · {#} threads|Ядер: {1} · потоков: {2}
Graphics|Видеокарта
Power plan|Схема питания
Custom settings|Особые настройки
Your laptop's fan mode follows the profile above. For custom fan curves use the maker's app:|Режим вентиляторов ноутбука следует профилю выше. Для своих кривых используйте приложение производителя:
Windows has no standard way to set fan speeds on this laptop|В Windows нет стандартного способа задать скорость вентиляторов на этом ноутбуке
Installed · open|Установлено · открыть
Made for {} PCs · get it|Для компьютеров {=1} · скачать
Free & open source · works with most PCs|Бесплатно и с открытым кодом · подходит для большинства ПК
Graphics card fan curve · free|Кривая вентилятора видеокарты · бесплатно
CPU cooling and clocks|Охлаждение и частоты процессора
Windows power mode|Режим питания Windows
ASUS fan profile|Профиль вентиляторов ASUS
Lenovo fan profile|Профиль вентиляторов Lenovo
CPU load|Загрузка процессора
GPU temp|Темп. GPU
GPU fan|Вентилятор GPU
GPU power|Мощность GPU
Temperature and fan readings appear here for NVIDIA graphics cards.|Для видеокарт NVIDIA здесь показаны температура и вентиляторы.
no shortcut|нет сочетания
Recorder component missing|Не хватает компонента записи
Starting…|Запуск…
Stop & save|Остановить и сохранить
Recording · {#}|Идёт запись · {1}
Encoded with {}|Кодирование: {=1}
No clips yet|Клипов пока нет
Turn on Instant Replay and press {} after something cool happens.|Включите мгновенный повтор и нажмите {1} после яркого момента.
Copy, then paste into Discord, WhatsApp or a folder|Скопируйте и вставьте в Discord, WhatsApp или папку
Rename|Переименовать
Delete (moves to Recycle Bin)|Удалить (в корзину)
Clip|Клип
Recording|Видеозапись
Click again to delete|Нажмите ещё раз для удаления
Click again|Нажмите ещё раз
Scan with your phone|Отсканируйте телефоном
Your phone must be on the same Wi-Fi. The link works for {} minutes.|Телефон должен быть в той же сети Wi-Fi. Ссылка действует {1} мин.
{} is already used by another app. Pick a different shortcut.|{1} уже занято другим приложением. Выберите другое сочетание.
Press keys…|Нажмите клавиши…
Use a modifier like Alt or Ctrl, or an F key.|Используйте модификатор, например Alt или Ctrl, либо клавишу F.
Use a modifier like Ctrl or Alt, or an F key.|Используйте модификатор, например Ctrl или Alt, либо клавишу F.
A voice installed on this {}, pitched up a little|Голос, установленный на этом компьютере, чуть повыше тоном
Groq has no voice of its own, so a {} voice is used|У Groq нет своего голоса, поэтому используется голос {1}
Set up|Настроить
Paste your {} API key|Вставьте ваш API-ключ {=1}
Get a {}key ↗|Получить ключ ↗
free|бесплатно
Paid|Платно
Recommended|Рекомендуется
In use|Используется
Key {}|Ключ {1}
Not connected|Не подключено
Use this|Выбрать это
Forget key|Забыть ключ
Checking…|Проверка…
Checking for updates…|Проверка обновлений…
You're up to date|У вас последняя версия
You're up to date · checked at {}|У вас последняя версия · проверено в {1}
Downloading version {} · {}%|Загрузка версии {1} · {2}%
Version {} is ready to install|Версия {1} готова к установке
Could not check for updates: {}|Не удалось проверить обновления: {1}
Microsoft Store keeps this version up to date|Эту версию обновляет Microsoft Store
Updates disabled for this build|Обновления в этой сборке отключены
Update server answered {#}|Сервер обновлений ответил: {1}
The update is not signed by HoverDock, so it was not downloaded|Обновление не подписано HoverDock, поэтому не скачано
The download was damaged. It will be tried again later.|Загрузка повреждена. Попробуем снова позже.
Open source|Открытый исходный код
Local models|Локальные модели
Added|Добавлено
Custom AI|Свой ИИ
Any command: a script, an API client, another CLI…|Любая команда: скрипт, клиент API, другой CLI…
Any tool|Любой инструмент
HoverDock can add its hooks to Claude Code for you. Your existing hooks are kept and a backup is made.|HoverDock может сам добавить свои хуки в Claude Code. Ваши хуки сохранятся, будет сделана резервная копия.
Enable|Включить
Disable|Отключить
Codex runs a program when a turn finishes. Add this line to|Codex запускает программу после каждого хода. Добавьте эту строку в
Start Aider with a notification command:|Запустите Aider с командой уведомления:
My AI|Мой ИИ
Any tool that can run a command when it finishes (a hook, a script, a Makefile) can notify HoverDock. Change the name to whatever you like; add|Любой инструмент, способный выполнить команду по завершении (хук, скрипт, Makefile), может уведомить HoverDock. Замените имя на любое и добавьте
to show your own message.|чтобы показать своё сообщение.
When it finishes|Когда закончит
When it needs you|Когда ждёт вас
Send a test notification|Отправить тестовое уведомление
Enabled. The notch tells you when Claude Code is done or needs you|Включено. Вырез сообщит, когда Claude Code закончит или будет ждать вас
Not enabled|Не включено
Writes hooks to {} (a backup is kept next to it).|Записывает хуки в {1} (рядом остаётся копия).
Move up|Переместить вверх
Edit|Изменить
Edit command|Изменить команду
No open tasks.|Открытых задач нет.
No open tasks|Открытых задач нет
Keep awake is on|Режим «Не давать спать» включён
Muted|Без звука
Unmute|Включить звук
No blur or decorative motion. Easiest on the processor and graphics card|Без размытия и декоративной анимации. Меньше всего нагружает процессор и видеокарту
Every effect on, even on a modest computer|Все эффекты включены, даже на слабом компьютере
Auto: Light on this computer {}|Авто: «Лёгкий» на этом компьютере {1}
Auto: Smooth on this computer|Авто: «Плавный» на этом компьютере
Turned off after the graphics driver crashed. Switch it on to try again.|Отключено после сбоя графического драйвера. Включите, чтобы попробовать снова.
empty|пусто
Clean|Почистить
{#} found|Найдено: {1}
Nothing to clean|Чистить нечего
Clean {#}|Очистить: {1}
No startup apps found.|Приложений в автозагрузке нет.
Set for all users. Change it in Task Manager (needs administrator).|Задано для всех пользователей. Измените в диспетчере задач (нужен администратор).
Tuning up…|Идёт обслуживание…
Clearing junk, freeing memory and refreshing DNS.|Удаляем мусор, освобождаем память и обновляем DNS.
Clearing junk and refreshing DNS.|Удаляем мусор и обновляем DNS.
All done|Всё готово
Freed {} of disk space and {} of memory.|Освобождено: {1} на диске и {2} памяти.
Freed {} of disk space.|Освобождено на диске: {1}.
Empty the Recycle Bin? This cannot be undone.|Очистить корзину? Это действие нельзя отменить.
Cleaning…|Очистка…
Cleaned|Очищено
Memory freed|Память освобождена
{} given back to your apps.|Приложениям возвращено: {1}.
DNS refreshed|DNS обновлён
Sites that would not load may work now.|Сайты, которые не открывались, теперь могут заработать.
Temporary files|Временные файлы
Recycle Bin|Корзина
Only on Windows|Только в Windows
On. Your taskbar floats in pills|Включено. Панель задач парит капсулами
Move left|Переместить влево
Move right|Переместить вправо
Remove from the island|Убрать с острова
Add to the island|Добавить на остров
Lyrics|Текст песни
Enable lyrics|Включить тексты песен
Could not save the lyrics setting.|Не удалось сохранить настройку текстов.
Try again|Повторить
Share the song title and artist with LRCLIB to follow along.|Передайте название и исполнителя в LRCLIB, чтобы следить за текстом.
Finding lyrics…|Ищем текст песни…
Track changed.|Трек сменился.
Instrumental|Инструментал
No lyrics available for this track.|Для этого трека нет текста.
Lyrics unavailable for this track.|Текст этого трека недоступен.
@Open {}|Открыть вкладку «{1}»
Island tab|Вкладка острова
Start a 25 minute focus session|Начать 25-минутный сеанс фокуса
Pomodoro|Помодоро
Turn off Keep Awake|Разрешить уход в сон
Keep the Mac awake|Не давать Mac уснуть
Keep the PC awake|Не давать ПК уснуть
Prevents sleep and screen off|Не даёт уснуть и погасить экран
Mute HoverDock sounds|Выключить звуки HoverDock
Unmute HoverDock sounds|Включить звуки HoverDock
Mute / unmute system volume|Выключить / включить системный звук
Save clip (Instant Replay)|Сохранить клип (мгновенный повтор)
Saves the last moments of your screen|Сохраняет последние моменты с экрана
Stop recording|Остановить запись
Start screen recording|Начать запись экрана
Screen + sound|Экран и звук
Open clips|Открыть клипы
Open Clips|Открыть «Клипы»
Opens HoverDock|Открывает HoverDock
Fan & power profiles|Профили вентиляторов и питания
Open the prompter|Открыть суфлёра
Scrolls your text under the camera|Прокручивает ваш текст под камерой
Change theme|Сменить тему
All apps|Все приложения
started|запущено
done|готово
running|выполняется
error|ошибка
needs you|ждёт вас
starts soon|скоро начнётся
{} · started|{1} · запущено
{} · done|{1} · готово
{} · running|{1} · выполняется
{} · error|{1} · ошибка
{} · needs you|{1} · ждёт вас
{} · starts soon|{1} · скоро начнётся
OK|ОК
Nothing playing|Ничего не играет
Open player|Открыть плеер
Up {#}h {#}m|Работает {1} ч {2} мин
Thinking|Думает
Thinking…|Думает…
Paused|Приостановлено
Clock & agenda|Часы и повестка
Controls|Управление
Keep at least one tab|Оставьте хотя бы одну вкладку
On the island|На острове
Available|Доступные
Could not save tabs. Try again.|Не удалось сохранить вкладки. Повторите.
Local history is full. Delete an old chat or disable saving.|Локальная история заполнена. Удалите старый чат или отключите сохранение.
Checking providers…|Проверка провайдеров…
Cloud API · uses your key|Облачный API · ваш ключ
Add a key in Voice settings|Добавьте ключ в настройках голоса
Local · on this computer|Локально · на этом компьютере
Start Ollama or install a model|Запустите Ollama или установите модель
Uses your CLI sign-in|Использует ваш вход в CLI
Install and sign in to {}|Установите {=1} и выполните вход
Chats|Чаты
New chat|Новый чат
{} · Working|{1} · Работа идёт
{} · Working…|{1} · Работает…
{} · Check reply|{1} · Проверьте ответ
{} is thinking…|{=1} думает…
Select to copy|Выделите, чтобы скопировать
Ask|Спросить
What are you working on?|Над чем вы работаете?
Ask a question or attach a text file for review.|Задайте вопрос или прикрепите текстовый файл на проверку.
Ask anything…   Shift + Enter for a new line|Спросите что угодно…   Shift + Enter для новой строки
Ask anything… Shift + Enter for a new line|Спросите что угодно… Shift + Enter для новой строки
Message|Сообщение
Attach text · 24 KB|Прикрепить текст · 24 КБ
Plan|План
Graph|Схема
Review code|Проверить код
Summarize|Кратко пересказать
Delete a chat to create another|Удалите чат, чтобы создать новый
New chat (Ctrl+N)|Новый чат (Ctrl+N)
Start a new chat to change providers|Чтобы сменить провайдера, начните новый чат
Provider|Провайдер
Attached text file|Прикреплённый текстовый файл
Reply ready|Ответ готов
No reply|Нет ответа
Stopped|Остановлено
Check Assistant|Проверьте ассистента
Could not load Assistant. Reopen the tab to retry.|Не удалось загрузить ассистента. Откройте вкладку заново.
Project name|Название проекта
Save messages on this computer, unencrypted|Сохранять сообщения на этом компьютере без шифрования
Default model|Модель по умолчанию
Local model|Локальная модель
Save on this computer|Сохранить на этом компьютере
Start Ollama|Запустить Ollama
API keys|Ключи API
Chat only · No automatic edits · Sends recent messages and the selected file to your provider.|Только чат · Без автоматических правок · Недавние сообщения и выбранный файл отправляются провайдеру.
Confirm delete|Подтвердить удаление
Use a text file up to 24 KB.|Выберите текстовый файл до 24 КБ.
Select a UTF-8 text file.|Выберите текстовый файл UTF-8.
Complete step|Завершить шаг
Keep|Оставить
Discard|Отбросить
Copy patch|Копировать патч
Copy code|Копировать код
No microphone|Нет микрофона
HoverDock was not allowed to use the microphone. Allow it in your system privacy settings.|HoverDock запрещён доступ к микрофону. Разрешите его в настройках конфиденциальности системы.
Talk later|Поговорим позже
Dictating… speak freely|Диктовка… говорите свободно
Talk to me. Press the shortcut again to stop.|Говорите. Нажмите сочетание клавиш ещё раз, чтобы остановить.
Stops when you pause. The clean text is typed where your cursor is.|Останавливается, когда вы делаете паузу. Чистый текст появится там, где курсор.
Ask anything, or tell me what to do.|Спросите что угодно или скажите, что сделать.
Press the shortcut whenever you want to chat again.|Нажмите сочетание клавиш, когда захотите поговорить снова.
I didn't hear anything|Ничего не слышно
Try again a little closer to the microphone.|Попробуйте ещё раз, чуть ближе к микрофону.
Cleaning it up…|Приводим в порядок…
HoverDock could not reach the AI. Try again.|HoverDock не смог связаться с ИИ. Повторите.
No answer came back. Try again.|Ответ не пришёл. Повторите.
Connect an AI to talk to me|Подключите ИИ, чтобы говорить со мной
Free with a Google Gemini key. It takes a minute.|Бесплатно с ключом Google Gemini. Займёт минуту.
Set up voice|Настроить голос
Something went wrong|Что-то пошло не так
Typed|Напечатано
file|файл
files|файлов
Finished|Завершено
Finished its task|Задача выполнена
Finished in {}|Выполнено за {1}
Needs your attention|Требует внимания
Task finished|Задача завершена
Exited with code {#}|Завершено с кодом {1}
Open terminal|Открыть терминал
Open desktop|Открыть рабочий стол
Mute app|Заглушить
Translate|Перевести
Translating…|Перевод…
Translation copied|Перевод скопирован
Text copied|Текст скопирован
Copy text|Копировать текст
Voice settings|Настройки голоса
New notification|Новое уведомление
Undo|Отменить
No text found in that area|В этой области текст не найден
Could not read the screen|Не удалось прочитать экран
Could not copy the text|Не удалось скопировать текст
Select a smaller area|Выделите область поменьше
Windows text recognition is not available. Add a language with OCR in Windows settings.|Распознавание текста Windows недоступно. Добавьте язык с OCR в параметрах Windows.
Add an API key in Voice settings first.|Сначала добавьте ключ API в настройках голоса.
Response timed out.|Время ожидания ответа истекло.
Provider unreachable. Check the connection.|Провайдер недоступен. Проверьте подключение.
Provider returned {}. Check the model, credentials and quota.|Провайдер вернул {1}. Проверьте модель, ключ и квоту.
Provider stopped the reply.|Провайдер прервал ответ.
Connection interrupted|Соединение прервано
Incomplete response. Please retry.|Ответ неполный. Повторите.
Empty response. Try another model.|Пустой ответ. Попробуйте другую модель.
Another request is active.|Уже выполняется другой запрос.
Start Ollama first.|Сначала запустите Ollama.
Cannot start Ollama.|Не удаётся запустить Ollama.
Select an installed Ollama model.|Выберите установленную модель Ollama.
CLI not found. Install the provider, then reopen Assistant.|CLI не найден. Установите провайдера и заново откройте ассистента.
Check {} sign-in, CLI version and model, then try again.|Проверьте вход в {1}, версию CLI и модель, затем повторите.
Could not find that terminal window|Не удалось найти это окно терминала
Opened in a new terminal|Открыто в новом терминале
Could not open a terminal: {}|Не удалось открыть терминал: {1}
Running…|Выполняется…
Break is over. Back to it!|Перерыв окончен. За дело!
Time is up!|Время вышло!
Reminder|Напоминание
Clean Links|Очистка ссылок
Removed tracking from the copied link|Из скопированной ссылки убрано отслеживание
HoverDock update|Обновление HoverDock
Version {} is ready. It installs the next time HoverDock restarts.|Версия {1} готова. Она установится при следующем перезапуске HoverDock.
Clip not saved|Клип не сохранён
Recording not saved|Запись не сохранена
Clips shortcut taken|Сочетание для клипов занято
Recorder|Средство записи
Instant Replay is off|Мгновенный повтор выключен
Turn on Instant Replay in Clips to save the last moments with a shortcut.|Включите мгновенный повтор в разделе «Клипы», чтобы сохранять последние моменты сочетанием клавиш.
Started · press {} again to stop|Запись начата · нажмите {1} ещё раз, чтобы остановить
{} is used by another app. Choose a different one in Clips.|{1} занято другим приложением. Выберите другое в разделе «Клипы».
Your desktop is already tidy|На рабочем столе уже порядок
Only shortcuts and folders are left on it.|На нём остались только ярлыки и папки.
Tidied {#} files|Убрано файлов: {1}
Tidied {#} file|Прибрано файлов: {1}
Sorted into {} on your desktop.|Разложено в {1} на рабочем столе.
Couldn't move the files|Не удалось переместить файлы
They may be open in another app.|Возможно, они открыты в другом приложении.
Added {#} items to the shelf|Добавлено на полку: {1}
Sent “{}” to your phone|«{=1}» отправлено на телефон
Could not launch {}|Не удалось запустить {=1}
{} started|{=1} запущен
Bluetooth connected|Bluetooth подключён
Bluetooth unavailable|Bluetooth недоступен
Downloading|Загружается
Download complete|Загрузка завершена
Conversion finished|Преобразование завершено
Conversion already running|Преобразование уже идёт
Conversion failed. Check input format and codec.|Преобразовать не удалось. Проверьте формат файла и кодек.
Missing file|Файл не найден
Select a shelf file|Выберите файл на полке
Select a media file|Выберите медиафайл
No Git repository in work folder|В рабочей папке нет репозитория Git
{} · {} changed|{1} · изменено: {2}
Desktop is clean|На рабочем столе чисто
This is a test notification from HoverDock|Это тестовое уведомление от HoverDock
Notes are full. Make space in Tasks.|Заметки заполнены. Освободите место в задачах.
Write a note first|Сначала напишите заметку
Freezing fog|Ледяной туман
Light drizzle|Слабая морось
Heavy drizzle|Сильная морось
Violent showers|Очень сильные ливни
Thunderstorm, hail|Гроза с градом
Left behind by installers and apps|Осталось после установщиков и приложений
Windows temp|Временные файлы Windows
The shared temp folder|Общая временная папка
Crash reports|Отчёты о сбоях
Memory dumps from apps that crashed|Дампы памяти аварийно завершённых приложений
Browser caches|Кэш браузеров
Chrome, Edge, Brave, Firefox. Sites load again from the web|Chrome, Edge, Brave, Firefox. Сайты загрузятся из интернета заново
Deleted files. Emptying it cannot be undone|Удалённые файлы. Очистку корзины нельзя отменить
You|Вы
All users|Все пользователи
Startup folder|Папка автозагрузки
{#} tasks|Задач: {1}
{#} left to review|Осталось проверить: {1}
All reviewed|Всё проверено
Reset review|Сбросить проверку
Change graph|Схема изменений
Completed|Выполнено
Patch copied|Патч скопирован
Clipboard unavailable|Буфер обмена недоступен
Add attachment|Добавить вложение
Send message|Отправить сообщение
Stop generating|Остановить ответ
Context|Контекст
Total|Всего
Turn on Instant Replay and press|Включите мгновенный повтор и нажмите
after something cool happens.|после яркого момента.
Live|Прямой эфир
Import a card of saved actions. Example {"name":"Git","actions":["cmd:git","app:explorer"]}|Импортируйте карточку сохранённых действий. Пример {"name":"Git","actions":["cmd:git","app:explorer"]}
Answer your AI, see your day|Отвечайте ИИ, следите за днём
Answer Claude Code from the island|Отвечайте Claude Code прямо из острова
Read the command or file change, then allow or deny it without opening the terminal. Turn it on under AI & Developer.|Прочтите команду или изменение файла, затем разрешите или отклоните, не открывая терминал. Включается в разделе «ИИ и разработка».
AI limit rings|Кольца лимитов ИИ
See how much of your Claude and Codex limits is left and when they reset.|Смотрите, сколько осталось от лимитов Claude и Codex и когда они сбросятся.
Show Windows notifications in the notch and open the app with one click. Off until you turn it on in Settings.|Показывайте уведомления Windows в вырезе и открывайте приложение одним щелчком. Выключено, пока не включите в настройках.
Your own shortcuts|Свои сочетания клавиш
Change, add or remove every keyboard shortcut under Settings, Shortcuts.|Меняйте, добавляйте и удаляйте любые сочетания клавиш: «Настройки», «Сочетания клавиш».
A cleaner look|Более чистый вид
Grouped settings with quick links, a tighter Home, and new volume, notification and permission views in the notch.|Настройки по группам с быстрыми ссылками, компактная главная и новые виды громкости, уведомлений и разрешений в вырезе.
Six languages|Шесть языков
English, Turkish, German, Spanish, French and Russian. HoverDock follows your system; change it under Settings, General.|Английский, турецкий, немецкий, испанский, французский и русский. HoverDock берёт язык системы, сменить можно в «Настройки», «Общие».
Add a Google or Outlook iCal link. The notch reminds you five minutes before a meeting, with a Join button.|Добавьте ссылку iCal из Google или Outlook. Вырез напомнит за пять минут до встречи и покажет кнопку «Присоединиться».
Press Alt + Shift + T, drag over any text and it is copied. Translate it with your own AI key.|Нажмите Alt + Shift + T, выделите любой текст, и он скопируется. Переведите его со своим ключом ИИ.
Prompter|Суфлёр
Your text scrolls under the camera and stays hidden from screen sharing.|Ваш текст прокручивается под камерой и не виден при показе экрана.
Brightness in the notch|Яркость в вырезе
A short indicator when the brightness of a built-in screen changes.|Короткий индикатор при изменении яркости встроенного экрана.
Backup and signed updates|Резервные копии и подписанные обновления
Move your settings to another computer with one file. Updates now install only when signed by HoverDock.|Переносите настройки на другой компьютер одним файлом. Обновления теперь устанавливаются только с подписью HoverDock.
!high|!высокий
!medium|!средний
!low|!низкий
today|сегодня
tomorrow|завтра
next week|через неделю
Click a shortcut, then press the new keys. Backspace removes it, Esc cancels.|Щёлкните сочетание и нажмите новые клавиши. Backspace удаляет, Esc отменяет.
All shortcuts|Все сочетания клавиш
Clips and Voice have their own shortcuts on their pages|У «Клипов» и «Голоса» свои сочетания клавиш на их страницах
Reset shortcuts|Сбросить сочетания клавиш
The wheel shortcut works in every app.|Сочетание для колеса работает в любом приложении.
Inside HoverDock, outside text fields. The wheel shortcut works in every app.|Внутри HoverDock, вне текстовых полей. Сочетание для колеса работает в любом приложении.
Drag to reorder the eight slots.|Перетаскивайте, чтобы упорядочить восемь ячеек.
Another app already uses these keys|Эти клавиши уже заняты другим приложением
These keys also type {} on your keyboard|Эти клавиши также набирают {=1} на вашей клавиатуре
HoverDock already uses these keys|HoverDock уже использует эти клавиши
This key cannot be used|Эту клавишу использовать нельзя
`;
if (typeof module !== 'undefined') module.exports = globalThis.HD_TEXT;
