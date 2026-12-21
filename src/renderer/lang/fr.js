// Interface text, one "English|translation" pair per line.
// {} stands for any text. {1}, {2}… put the matched parts back, {=1} without translating them.
// {#} stands for a number or a size. A leading @ limits a pattern to labels, away from sentences.
globalThis.HD_TEXT = String.raw`
Desktop|Bureau
Collapse the sidebar|Réduire la barre latérale
Expand the sidebar|Développer la barre latérale
Search pages (Ctrl+K)|Rechercher des pages (Ctrl+K)
Search|Rechercher
Search pages|Rechercher des pages
Pages|Pages
Focus timer|Minuteur de concentration
Focus|Concentration
About HoverDock|À propos de HoverDock
Running|En cours d’exécution
Quick wheel - Tab|Roue rapide - Tab
Quick wheel|Roue rapide
Quick Wheel|Roue rapide
Keep awake|Maintenir éveillé
Sounds on / off|Activer / couper les sons
Quit HoverDock|Quitter HoverDock
Home|Accueil
Voice|Voix
Everyday|Quotidien
Music|Musique
Tasks|Tâches
Clipboard|Presse-papiers
Shelf|Étagère
Launcher|Lanceur
Clips|Clips
System|Système
Monitor|Moniteur
Processes|Processus
Optimize|Optimiser
Fan & Power|Ventilation et alimentation
AI & Developer|IA et développement
Personalise|Personnaliser
Wallpaper|Fond d’écran
Wallpapers|Fonds d’écran
Theme|Thème
Live activity|Activité en direct
Workspaces|Espaces de travail
Workspace|Espace de travail
Productivity|Productivité
Assistants|Assistants
Appearance|Apparence
Taskbar|Barre des tâches
Settings|Réglages
About|À propos
Open island|Ouvrir l’îlot
Space|Espace
Palette|Palette
Ready when you are|Prêt quand vous l’êtes
Start|Démarrer
Open|Ouvrir
Up next|À suivre
All tasks|Toutes les tâches
Recent activity|Activité récente
Nothing yet. Click the dot at the top of your screen to start.|Rien pour l’instant. Cliquez sur le point en haut de l’écran pour commencer.
Whatever is playing in Spotify, or in any app that uses the Windows media controls.|Ce qui est en lecture dans Spotify ou dans toute application utilisant les commandes multimédias de Windows.
Whatever is playing in Spotify or Apple Music.|Ce qui est en lecture dans Spotify ou Apple Music.
Synced lyrics|Paroles synchronisées
Priorities, due dates, a board and a calendar. Everything stays on this PC.|Priorités, échéances, tableau et calendrier. Tout reste sur ce PC.
Pomodoro sessions, timers and a stopwatch. The countdown lives in the notch while you work.|Sessions Pomodoro, minuteurs et chronomètre. Le compte à rebours reste dans l’encoche pendant que vous travaillez.
Pomodoro settings|Réglages Pomodoro
min|min
Short break|Pause courte
Long break|Pause longue
Long break every|Pause longue toutes les
sessions|sessions
Start the next phase automatically|Lancer automatiquement la phase suivante
Everything you copy, searchable. Click to copy again, pin what matters.|Tout ce que vous copiez, consultable. Cliquez pour recopier, épinglez l’essentiel.
opens it in the notch.|l’ouvre dans l’encoche.
Drag files onto the notch to park them. Drag them back out, open them, or send them to your phone with a QR code.|Glissez des fichiers sur l’encoche pour les mettre de côté. Vous pouvez les ressortir, les ouvrir ou les envoyer sur votre téléphone avec un code QR.
Your first three pinned apps appear on the quick wheel. The first six commands are pinned to the island’s home.|Vos trois premières applications épinglées apparaissent sur la roue rapide. Les six premières commandes sont épinglées à l’accueil de l’îlot.
Reset commands|Réinitialiser les commandes
+ New command|+ Nouvelle commande
Commands|Commandes
Talk to your PC. Open apps, control music, add tasks, set reminders, change the wallpaper, or dictate text into any app. Turkish, English or any language you speak.|Parlez à votre PC. Ouvrez des applications, contrôlez la musique, ajoutez des tâches, programmez des rappels, changez le fond d’écran ou dictez du texte dans n’importe quelle application. En turc, en anglais ou dans la langue de votre choix.
Talk to your PC|Parlez à votre PC
Command|Commande
Dictate|Dicter
Press the shortcut, say what you need, then pause.|Appuyez sur le raccourci, dites ce qu’il vous faut, puis marquez une pause.
Voice chat|Discussion vocale
Give a command|Donner une commande
Connect an AI|Connecter une IA
your voice goes only to the AI you choose, with your own key|votre voix n’est envoyée qu’à l’IA de votre choix, avec votre propre clé
01 · Make|01 · Créer
Get a free key|Obtenir une clé gratuite
Google AI Studio gives you a Gemini key in a minute. No card needed.|Google AI Studio vous fournit une clé Gemini en une minute. Aucune carte requise.
02 · Paste|02 · Coller
Add it once|Ajoutez-la une fois
It is encrypted and stored only on this PC.|Elle est chiffrée et enregistrée uniquement sur ce PC.
It is stored only on this Mac, in a file only your account can read.|Elle est enregistrée uniquement sur ce Mac, dans un fichier que seul votre compte peut lire.
03 · Talk|03 · Parler
Start talking|Commencer à parler
Everyday use stays within Google's free tier.|Un usage quotidien reste dans l’offre gratuite de Google.
Voice commands|Commandes vocales
Turn the voice shortcuts on or off|Activer ou désactiver les raccourcis vocaux
Speak replies|Lire les réponses
Answer commands out loud too (conversations are always spoken)|Répondre aussi à voix haute aux commandes (les conversations sont toujours parlées)
Conversation mode|Mode conversation
The command shortcut starts a chat: HoverDock answers out loud and keeps listening until you say goodbye|Le raccourci de commande lance une discussion : HoverDock répond à voix haute et vous écoute jusqu’à ce que vous disiez au revoir
Assistant voice|Voix de l’assistant
Made by your AI, so it sounds natural in any language|Générée par votre IA, elle sonne naturelle dans toutes les langues
Hear it|Écouter
Command shortcut|Raccourci de commande
Ask a question or tell HoverDock what to do|Posez une question ou dites à HoverDock quoi faire
Dictation shortcut|Raccourci de dictée
Speak freely; clean text is typed where your cursor is|Parlez librement ; un texte propre est saisi à l’emplacement du curseur
Things to say|Exemples à dire
Save the last moments with one key, or record your screen. Clips stay on this PC. Copy them into a chat, drag them anywhere, or send them to your phone.|Enregistrez les derniers instants d’une seule touche, ou filmez votre écran. Les clips restent sur ce PC. Copiez-les dans une discussion, glissez-les où vous voulez ou envoyez-les sur votre téléphone.
Open folder|Ouvrir le dossier
Instant Replay|Relecture instantanée
Off|Désactivé
Keeps the last|Garde les dernières
{#} seconds|{1} secondes
of your screen in the background. Press|de votre écran en arrière-plan. Appuyez sur
after something great happens and it's saved as a clip.|après un beau moment pour l’enregistrer en clip.
Save clip now|Enregistrer le clip
Record|Enregistrement
Ready|Prêt
Records your screen with sound until you stop. Press|Enregistre votre écran avec le son jusqu’à l’arrêt. Appuyez sur
to start and stop from anywhere, even in a game.|pour démarrer et arrêter de n’importe où, même en jeu.
Start recording|Lancer l’enregistrement
Your clips|Vos clips
Capture settings|Réglages de capture
Instant Replay length|Durée de la relecture instantanée
How much is kept and saved when you press the shortcut|La durée conservée et enregistrée quand vous appuyez sur le raccourci
{#} min|{1} min
Frame rate|Fréquence d’images
60 FPS is smoother for games, 30 FPS makes smaller files|60 FPS est plus fluide pour les jeux, 30 FPS donne des fichiers plus petits
Quality|Qualité
Encoded on your graphics card when possible, so games keep their frame rate|Encodage par la carte graphique si possible, pour préserver la fluidité des jeux
High|Élevée
Balanced|Équilibrée
Small files|Petits fichiers
Record PC sound|Enregistrer le son du PC
Games, music, calls: everything you hear|Jeux, musique, appels : tout ce que vous entendez
Microphone|Microphone
Add your voice to clips and recordings|Ajouter votre voix aux clips et aux enregistrements
Show the mouse pointer|Afficher le pointeur de la souris
Include the cursor in clips|Inclure le curseur dans les clips
Save clip shortcut|Raccourci d’enregistrement du clip
Saves the Instant Replay|Enregistre la relecture instantanée
Record shortcut|Raccourci d’enregistrement
Starts and stops a recording|Démarre et arrête un enregistrement
Save to|Enregistrer dans
Change…|Modifier…
Copy|Copier
To phone|Vers le téléphone
Show|Afficher
Close|Fermer
Done|Terminé
Live hardware usage, updated every second.|Utilisation du matériel en direct, actualisée chaque seconde.
Running apps and processes. Click “End task” twice to close one.|Applications et processus en cours. Cliquez deux fois sur « Fin de tâche » pour en fermer un.
Windows Task Manager|Gestionnaire des tâches de Windows
Activity Monitor|Moniteur d’activité
Pick a wallpaper for your desktop, or add your own pictures. They are also one scroll away in the island's Wallpaper tab.|Choisissez un fond d’écran pour votre bureau ou ajoutez vos propres images. Ils sont aussi à portée de main dans l’onglet Fond d’écran de l’îlot.
Clear out junk, free up memory and choose what starts with your PC. Nothing here needs administrator rights, and files that are in use are always skipped.|Supprimez les fichiers inutiles, libérez de la mémoire et choisissez ce qui démarre avec votre PC. Aucun droit d’administrateur requis, et les fichiers en cours d’utilisation sont toujours ignorés.
Scan again|Relancer l’analyse
Give your PC a quick tune-up|Offrez un coup de neuf à votre PC
Removes temporary files and crash reports, frees memory and refreshes DNS. Your files are not touched.|Supprime les fichiers temporaires et les rapports d’incident, libère de la mémoire et actualise le DNS. Vos fichiers ne sont pas touchés.
Optimize now|Optimiser maintenant
Junk files|Fichiers inutiles
Scanning…|Analyse…
Clean selected|Nettoyer la sélection
Memory|Mémoire
in use|utilisée
Free up memory|Libérer de la mémoire
Refresh DNS|Actualiser le DNS
Tidy the desktop|Ranger le bureau
Startup apps|Applications au démarrage
What opens when you sign in. Fewer apps, faster start.|Ce qui s’ouvre à la connexion. Moins d’applications, démarrage plus rapide.
Reading startup apps…|Lecture des applications au démarrage…
Give the Windows taskbar the island look: soft floating pills around your apps and the tray, with the desktop showing in between. Everything on it keeps working, and turning it off brings the normal taskbar back.|Donnez à la barre des tâches de Windows le style de l’îlot : des pastilles flottantes autour de vos applications et de la zone de notification, avec le bureau visible entre elles. Tout continue de fonctionner, et la désactivation rétablit la barre habituelle.
Companion bar|Barre compagnon
Centered window groups, scroll for app volume, music and desktop switching|Groupes de fenêtres centrés, molette pour le volume des applications, la musique et les bureaux
Smart opacity|Opacité intelligente
Solid over maximized windows, translucent over the desktop|Opaque sur les fenêtres agrandies, translucide sur le bureau
Auto-hide|Masquage automatique
Move to the lower screen edge to reveal the companion|Amenez le pointeur au bas de l’écran pour afficher la barre compagnon
Presets|Préréglages
Choose a shape, then turn on Island taskbar.|Choisissez une forme, puis activez la barre des tâches en îlot.
Orbit|Orbite
Compact|Compacte
Float|Suspendue
Timer progress|Progression du minuteur
Show focus progress on the HoverDock taskbar button, even when minimized.|Afficher la progression de la concentration sur le bouton HoverDock de la barre des tâches, même réduit.
Tray shortcut|Raccourci de la zone de notification
Left-click the tray icon for the quick wheel. Right-click for the full menu.|Clic gauche sur l’icône de notification pour la roue rapide. Clic droit pour le menu complet.
Island taskbar|Barre des tâches en îlot
Style|Style
Island makes a pill for each group of buttons. Floating keeps one long pill.|Îlot crée une pastille par groupe de boutons. Flottante garde une seule longue pastille.
Island|Îlot
Floating|Flottante
Space around|Espace autour
The gap above and below the pills|L’écart au-dessus et au-dessous des pastilles
Corners|Coins
Fully round, or a softer square|Complètement arrondis, ou carrés adoucis
Round|Ronds
Soft|Doux
Square|Carrés
Works on Windows 10 and 11. The shape follows your taskbar as apps open and close.|Fonctionne sous Windows 10 et 11. La forme suit votre barre des tâches à mesure que les applications s’ouvrent et se ferment.
Profiles tuned for this PC: quieter fans when you work, full speed when you play.|Des profils adaptés à ce PC : ventilateurs discrets au travail, pleine vitesse en jeu.
Refresh|Actualiser
Reading your hardware…|Lecture de votre matériel…
Silent|Silencieux
Lower clocks and passive cooling. The CPU slows down before the fans speed up.|Fréquences réduites et refroidissement passif. Le processeur ralentit avant que les ventilateurs n’accélèrent.
Best for work, browsing and night time|Idéal pour le travail, la navigation et la nuit
Windows' default. Full speed when needed, fans ramp up gradually.|Réglage par défaut de Windows. Pleine vitesse au besoin, les ventilateurs accélèrent progressivement.
Best for everyday use|Idéal au quotidien
Performance|Performances
Maximum clocks and active cooling. Fans spin up early to keep everything cool.|Fréquences maximales et refroidissement actif. Les ventilateurs démarrent tôt pour tout garder au frais.
Best for games, rendering and builds|Idéal pour les jeux, le rendu et la compilation
Auto|Auto
Silent on battery, Balanced when plugged in, Performance while a game runs full screen.|Silencieux sur batterie, Équilibré sur secteur, Performances quand un jeu tourne en plein écran.
Fan curves|Courbes des ventilateurs
Restore Windows defaults|Rétablir les valeurs de Windows
Changes the active power plan only. No administrator rights needed, nothing is installed.|Modifie uniquement le mode de gestion de l’alimentation actif. Aucun droit d’administrateur requis, rien n’est installé.
Connect the AI you actually use: Claude Code, Codex, Gemini CLI, Aider, Copilot, a local model or your own command. Nothing here is required.|Connectez l’IA que vous utilisez vraiment : Claude Code, Codex, Gemini CLI, Aider, Copilot, un modèle local ou votre propre commande. Rien n’est obligatoire ici.
AI agents|Agents IA
Add the ones you use. They appear in the launcher, the palette and the island's Home.|Ajoutez ceux que vous utilisez. Ils apparaissent dans le lanceur, la palette et l’accueil de l’îlot.
Notifications from your AI|Notifications de votre IA
Get a notch alert when your agent finishes or needs you, with a button that jumps back to its terminal. Pick your tool:|Recevez une alerte dans l’encoche quand votre agent termine ou a besoin de vous, avec un bouton pour revenir à son terminal. Choisissez votre outil :
Terminal sessions|Sessions de terminal
Notify me when anything started from HoverDock finishes. Works with any command line tool, nothing to set up|Me prévenir quand tout ce qui a été lancé depuis HoverDock se termine. Fonctionne avec tout outil en ligne de commande, sans configuration
Claude Code usage|Utilisation de Claude Code
from local transcripts in ~/.claude|d’après les journaux locaux dans ~/.claude
AI usage|Utilisation de l’IA
Token usage shows up here for tools that keep local transcripts HoverDock can read. Today that's Claude Code; if you don't use it, there's nothing to set up.|La consommation de tokens s’affiche ici pour les outils qui conservent des journaux locaux lisibles par HoverDock. Aujourd’hui, il s’agit de Claude Code ; si vous ne l’utilisez pas, il n’y a rien à configurer.
Listening ports|Ports à l’écoute
Pick a preset, build your own, or load a theme file.|Choisissez un préréglage, créez le vôtre ou chargez un fichier de thème.
Import|Importer
Export|Exporter
Good evening!|Bonne soirée !
Good evening|Bonsoir
Good morning|Bonjour
Good afternoon|Bon après-midi
Good night|Bonne nuit
Hello!|Salut !
Live preview of your island|Aperçu en direct de votre îlot
Background|Arrière-plan
What fills the open island|Ce qui remplit l’îlot ouvert
Solid|Uni
Theme lights|Lumières du thème
Image|Image
Colour|Couleur
Base colour of the island|Couleur de base de l’îlot
Opacity|Opacité
Adjust the closed notch. Open panels stay opaque.|Ajuste l’encoche fermée. Les panneaux ouverts restent opaques.
Top glow|Halo supérieur
The soft light at the top of the island|La lumière douce en haut de l’îlot
Accent|Accentuation
Custom|Personnalisé
Glow strength|Intensité du halo
From a hint to a halo|D’un léger reflet à une auréole
Island image|Image de l’îlot
Your own picture behind the island|Votre propre image derrière l’îlot
Remove|Retirer
Choose image|Choisir une image
Image dimming|Assombrissement de l’image
Keeps the island readable|Garde l’îlot lisible
Image blur|Flou de l’image
Frosted look|Effet givré
Custom theme|Thème personnalisé
Base|Fond
Light 1|Lumière 1
Light 2|Lumière 2
Light 3|Lumière 3
Animated background|Arrière-plan animé
The lights slowly drift and breathe|Les lumières dérivent doucement et respirent
Animation speed|Vitesse d’animation
Slow ↔ fast|Lent ↔ rapide
Glass notch|Encoche en verre
A translucent, frosted island instead of solid black|Un îlot translucide et givré au lieu d’un noir uni
Background image|Image d’arrière-plan
Use your own wallpaper (PNG, JPG, WEBP, GIF)|Utiliser votre propre fond d’écran (PNG, JPG, WEBP, GIF)
Keeps text readable|Garde le texte lisible
Frosted glass effect|Effet verre dépoli
Make HoverDock yours.|Faites de HoverDock le vôtre.
General|Général
Language|Langue
Automatic follows your system|Automatique suit votre système
Automatic|Automatique
Tab for quick wheel|Tab pour la roue rapide
Inside HoverDock, outside text fields. Use Ctrl + Alt + Q from any app on Windows.|Dans HoverDock, hors des champs de texte. Utilisez Ctrl + Alt + Q depuis n’importe quelle application sous Windows.
Inside HoverDock, outside text fields. Use Control + Option + Q from any app.|Dans HoverDock, hors des champs de texte. Utilisez Control + Option + Q depuis n’importe quelle application.
Start with Windows|Démarrer avec Windows
Start at login|Ouvrir à la connexion
Run quietly in the background after you sign in|S’exécute discrètement en arrière-plan après votre connexion
Sounds|Sons
Open, close and notification sounds|Sons d’ouverture, de fermeture et de notification
Sound volume|Volume des sons
How loud HoverDock's own sounds are|Le volume des sons propres à HoverDock
Test|Tester
Stop the PC and screen from going to sleep|Empêche le PC et l’écran de se mettre en veille
Stop the Mac and screen from going to sleep|Empêche le Mac et l’écran de se mettre en veille
Working folder|Dossier de travail
Commands open here (for example your projects folder)|Les commandes s’ouvrent ici (par exemple votre dossier de projets)
Smoothness|Fluidité
Auto picks Light on modest PCs|Auto choisit Léger sur les PC modestes
Smooth|Fluide
Light|Léger
Use the graphics card|Utiliser la carte graphique
Turn off if your PC freezes or flickers with HoverDock. Takes effect after a restart.|Désactivez si votre PC se fige ou scintille avec HoverDock. Prend effet après un redémarrage.
Restart HoverDock|Redémarrer HoverDock
To apply the graphics change|Pour appliquer le changement graphique
Restart now|Redémarrer maintenant
Notch|Encoche
Hide during full-screen apps|Masquer en plein écran
Games, videos and presentations get the whole screen. The shortcut still opens the island.|Jeux, vidéos et présentations occupent tout l’écran. Le raccourci ouvre toujours l’îlot.
Open on hover|Ouvrir au survol
Open the island by resting the cursor on the dot, no click needed|Ouvrir l’îlot en posant le pointeur sur le point, sans cliquer
Show what's playing|Afficher la lecture en cours
Turn the dot into a live music bar while something plays|Transforme le point en barre musicale animée pendant la lecture
Hover to peek|Aperçu au survol
Hovering the music bar shows the song and controls|Le survol de la barre musicale affiche le morceau et les commandes
Task badge|Badge des tâches
Show how many tasks are due today next to the dot|Affiche à côté du point le nombre de tâches à échéance aujourd’hui
Size|Taille
How big the open island is|La taille de l’îlot ouvert
Regular|Normale
How fast the island morphs|La vitesse de transformation de l’îlot
Relaxed|Posée
Normal|Normal
Snappy|Vive
Island tabs|Onglets de l’îlot
Choose the tabs in the open island and their order. Keep at least one tab. The logo always opens Home.|Choisissez les onglets de l’îlot ouvert et leur ordre. Gardez-en au moins un. Le logo ouvre toujours l’accueil.
Notch position|Position de l’encoche
Drag the notch left or right to move it. Reset puts it back in the middle.|Faites glisser l’encoche à gauche ou à droite pour la déplacer. Réinitialiser la remet au centre.
Reset position|Réinitialiser la position
Indicators|Indicateurs
A short indicator in the notch when you press them|Un court indicateur dans l’encoche quand vous appuyez dessus
A short indicator in the notch when you press it|Un court indicateur dans l’encoche quand vous appuyez
Volume HUD|Indicateur de volume
Show the volume level in the notch when it changes|Affiche le niveau du volume dans l’encoche quand il change
Brightness HUD|Indicateur de luminosité
Show the brightness of a built-in screen in the notch when it changes|Affiche dans l’encoche la luminosité d’un écran intégré quand elle change
App notifications|Notifications des applications
Show Windows notifications in the island|Afficher les notifications Windows dans l’îlot
Messages and mail from other apps appear in the notch. Click Open to go to the app. Nothing is saved or sent.|Les messages et e-mails d’autres applications apparaissent dans l’encoche. Cliquez sur Ouvrir pour aller à l’application. Rien n’est enregistré ni envoyé.
Windows blocked this. Turn on notification access for HoverDock in the window that opened, then try again.|Windows a bloqué cette action. Activez l’accès aux notifications pour HoverDock dans la fenêtre ouverte, puis réessayez.
Windows does not offer notification access on this computer.|Windows ne propose pas l’accès aux notifications sur cet ordinateur.
Show message text|Afficher le texte des messages
Turn off to see only which app sent it|Désactivez pour voir seulement l’application d’origine
Muted apps|Applications masquées
Click one to show it again|Cliquez sur l’une d’elles pour la réafficher
Clipboard history|Historique du presse-papiers
Remember what you copy|Mémoriser ce que vous copiez
Keep history after restart|Conserver l’historique après redémarrage
Off by default. Only pinned items survive a restart|Désactivé par défaut. Seuls les éléments épinglés sont conservés au redémarrage
Clean links|Nettoyer les liens
Strip tracking parameters (utm_, fbclid, si…) from copied links|Retire les paramètres de suivi (utm_, fbclid, si…) des liens copiés
Weather|Météo
Show weather|Afficher la météo
Free forecast from Open-Meteo, no account needed|Prévisions gratuites d’Open-Meteo, sans compte
City|Ville
Not set|Non définie
Not set yet|Pas encore définie
Search a city…|Rechercher une ville…
Units|Unités
Temperature unit|Unité de température
Shortcuts|Raccourcis
Open / close the island|Ouvrir / fermer l’îlot
Command palette|Palette de commandes
Command Palette|Palette de commandes
Copy text from the screen|Copier du texte depuis l’écran
Switch tabs in the island|Changer d’onglet dans l’îlot
or scroll|ou molette
Updates|Mises à jour
Checks for new versions in the background|Recherche les nouvelles versions en arrière-plan
What's new|Nouveautés
Check now|Vérifier
Restart & update|Redémarrer et mettre à jour
Install updates automatically|Installer automatiquement les mises à jour
Downloads quietly in the background and installs the next time HoverDock starts|Téléchargement discret en arrière-plan, installation au prochain démarrage de HoverDock
Data|Données
Data folder|Dossier des données
Settings, tasks, shelf and themes are stored only on this PC|Réglages, tâches, étagère et thèmes sont enregistrés uniquement sur ce PC
Settings, tasks, shelf and themes are stored only on this Mac|Réglages, tâches, étagère et thèmes sont enregistrés uniquement sur ce Mac
Backup|Sauvegarde
Settings, commands, tasks, pinned apps and prompter text. API keys, calendar links and clipboard history are left out. Import replaces your current settings and restarts HoverDock.|Réglages, commandes, tâches, applications épinglées et texte du prompteur. Les clés API, les liens de calendrier et l’historique du presse-papiers sont exclus. L’importation remplace vos réglages actuels et redémarre HoverDock.
Settings saved|Réglages enregistrés
Version|Version
A notch for your desktop. It lives quietly at the top of your screen and opens into music, tasks, a focus timer, your clipboard, a file shelf, an app launcher and a system monitor.|Une encoche pour votre bureau. Elle reste discrètement en haut de l’écran et s’ouvre sur la musique, les tâches, un minuteur de concentration, le presse-papiers, une étagère de fichiers, un lanceur d’applications et un moniteur système.
What's new in this version|Nouveautés de cette version
Ctrl + Alt + Space → Island|Ctrl + Alt + Espace → Îlot
Ctrl + Alt + K → Palette|Ctrl + Alt + K → Palette
Ctrl + Alt + V → Clipboard|Ctrl + Alt + V → Presse-papiers
Drag files onto the notch → Shelf|Glissez des fichiers sur l’encoche → Étagère
Tab → Quick wheel|Tab → Roue rapide
Choose which signals reach your island. History stays in memory until you quit.|Choisissez les signaux qui parviennent à votre îlot. L’historique reste en mémoire jusqu’à la fermeture.
Native compact mode · restart required|Mode compact natif · redémarrage requis
Use a minimal island and text wheel. Click to open full pages. Drag files via Shelf.|Utilise un îlot minimal et une roue textuelle. Cliquez pour ouvrir les pages complètes. Glissez les fichiers via l’Étagère.
Power|Alimentation
Low battery and charger changes|Batterie faible et changements de charge
Connected devices and battery where available|Appareils connectés et batterie si disponible
Active apps on the default input device|Applications actives sur le périphérique d’entrée par défaut
Downloads|Téléchargements
Watch temporary files in Downloads for size and speed|Surveiller la taille et la vitesse des fichiers temporaires dans Téléchargements
Send track title and artist to LRCLIB when music plays|Envoyer le titre et l’artiste à LRCLIB pendant la lecture
Developer status|État développeur
Git in your work folder and today’s latest local Codex session|Git dans votre dossier de travail et la dernière session Codex locale du jour
Active display|Écran actif
Follow the foreground window|Suivre la fenêtre au premier plan
Game mode|Mode jeu
Slow background checks and pause motion in full screen|Ralentit les vérifications en arrière-plan et fige les animations en plein écran
Quiet mode|Mode discret
Keep HoverDock notifications in history only|Garder les notifications de HoverDock dans l’historique seulement
Launch a setup, switch between windows or process a file from your shelf.|Lancez une configuration, passez d’une fenêtre à l’autre ou traitez un fichier de votre étagère.
Window Pocket|Poche à fenêtres
Drag a window to the top center and release to minimize it. Restore it here.|Glissez une fenêtre en haut au centre et relâchez pour la réduire. Restaurez-la ici.
Select any area. Windows reads the text on this computer and copies it.|Sélectionnez une zone. Windows lit le texte sur cet ordinateur et le copie.
Select area|Sélectionner une zone
Drag to reorder the eight slots. Use Ctrl + Alt + Q or Tab inside HoverDock.|Faites glisser pour réorganiser les huit emplacements. Utilisez Ctrl + Alt + Q ou Tab dans HoverDock.
Drag to reorder the eight slots. Use Control + Option + Q or Tab inside HoverDock.|Faites glisser pour réorganiser les huit emplacements. Utilisez Control + Option + Q ou Tab dans HoverDock.
Release to select|Relâchez pour choisir
Hold the shortcut, point at a sector and release Q|Maintenez le raccourci, visez un secteur et relâchez Q
Mouse side button|Bouton latéral de la souris
Use XButton1. The original mouse action can still fire.|Utilise XButton1. L’action d’origine de la souris peut encore se déclencher.
Diameter (%)|Diamètre (%)
Opacity (%)|Opacité (%)
Entry time (ms)|Durée d’entrée (ms)
New command|Nouvelle commande
Name|Nom
My AI agent|Mon agent IA
Icon|Icône
Command (cmd)|Commande (cmd)
Command (shell)|Commande (shell)
Run as|Exécuter dans
New terminal window|Nouvelle fenêtre de terminal
In the background|En arrière-plan
Cancel|Annuler
Save|Enregistrer
Quit HoverDock?|Quitter HoverDock ?
The notch and its shortcuts will stop until you open HoverDock again.|L’encoche et ses raccourcis seront inactifs jusqu’à la réouverture de HoverDock.
Quit|Quitter
Minimise|Réduire
Hide (HoverDock keeps running)|Masquer (HoverDock reste actif)
Previous|Précédent
Play / Pause|Lecture / Pause
Next|Suivant
Working|Traitement
Working…|Traitement…
Click to stop and save|Cliquer pour arrêter et enregistrer
Listening…|À l’écoute…
On|Activé
Drop to add to your shelf|Déposez pour ajouter à l’étagère
Files stay where they are. The shelf only keeps a link.|Les fichiers restent à leur place. L’étagère ne garde qu’un lien.
Allow|Autoriser
Deny|Refuser
Answer in terminal|Dans le terminal
Claude Code wants to use {}|Claude Code veut utiliser {=1}
{#} of {#}|{1} sur {2}
Scroll to the end first|Faites défiler jusqu’à la fin
Claude Code needs your permission|Claude Code a besoin de votre autorisation
Review|Examiner
Edit tabs|Modifier les onglets
Microphone in use|Micro en cours d’utilisation
Unmute system audio|Réactiver le son du système
Assistant|Assistant
Command palette (Ctrl+Alt+K)|Palette de commandes (Ctrl+Alt+K)
More controls|Plus de commandes
Close (Esc)|Fermer (Échap)
Talk to HoverDock|Parler à HoverDock
Open HoverDock|Ouvrir HoverDock
Reset|Réinitialiser
Home widgets|Widgets de l’accueil
Left widget|Widget de gauche
Right widget|Widget de droite
Back|Retour
Files added to Shelf|Fichiers ajoutés à l’étagère
Start a session|Démarrer une session
Dock apps|Applications du Dock
Mute|Couper le son
Idle|Inactif
No edits yet|Aucune modification
Lock|Verrouiller
Sleep|Mettre en veille
Restart|Redémarrer
Shut down|Éteindre
Ports|Ports
HoverDock · Quick wheel|HoverDock · Roue rapide
Actions|Actions
Play or pause|Lire ou mettre en pause
Toggle mute|Couper / rétablir le son
Open music|Ouvrir la musique
Quick note|Note rapide
Write something…|Écrivez quelque chose…
Note|Note
Tasks · Notes|Tâches · Notes
Save ↵|Enregistrer ↵
tidied|rangé
What's new in HoverDock|Nouveautés de HoverDock
Full changelog|Journal complet
Got it|Compris
Previous versions|Versions précédentes
Drag over the text you want to copy. Esc cancels.|Faites glisser sur le texte à copier. Échap pour annuler.
Prompter text|Texte du prompteur
Add your text in HoverDock, Workspaces, Prompter.|Ajoutez votre texte dans HoverDock, Espaces de travail, Prompteur.
Play or pause (Space)|Lire ou mettre en pause (Espace)
Back to the start|Revenir au début
Slower|Ralentir
Faster|Accélérer
Drag to move|Glisser pour déplacer
Open prompter|Ouvrir le prompteur
Paste what you want to say|Collez ce que vous voulez dire
Speed|Vitesse
Text size|Taille du texte
Hide from screen sharing|Masquer lors du partage d’écran
Only you see the prompter in calls and recordings|Vous seul voyez le prompteur pendant les appels et les enregistrements
Space plays and pauses. Arrow keys change the speed. Esc closes.|Espace lance ou met en pause. Les flèches changent la vitesse. Échap ferme.
AI limits|Limites de l’IA
5 hours|5 heures
{#}% left|{1} % restants
{}: {}% left|{1} : {2} % restants
Resets in {}|Réinitialisation dans {1}
{#}d {#}h|{1} j {2} h
{#}h {#}m|{1} h {2} min
{#}m|{1} min
Not started|Non commencé
Limits appear here after Codex runs on this computer, or after you turn on Claude limits below.|Les limites apparaissent ici après l’exécution de Codex sur cet ordinateur, ou après l’activation des limites Claude ci-dessous.
Read from local files on this computer. Updated when the tools are used.|Lu dans les fichiers locaux de cet ordinateur. Mis à jour quand les outils sont utilisés.
Live calendars|Calendriers en direct
Paste a secret iCal link|Coller un lien iCal secret
iCal link|Lien iCal
Add calendar|Ajouter un calendrier
Google Calendar: Settings, your calendar, Secret address in iCal format. Outlook: Settings, Shared calendars, Publish, ICS. Anyone with the link can read the calendar, so HoverDock stores it with your API keys.|Google Agenda : Paramètres, votre agenda, Adresse secrète au format iCal. Outlook : Paramètres, Calendriers partagés, Publier, ICS. Toute personne disposant du lien peut lire le calendrier, HoverDock le conserve donc avec vos clés API.
Connected|Connecté
Join|Rejoindre
Nothing in the next two weeks.|Rien dans les deux prochaines semaines.
Paste the full iCal link|Collez le lien iCal complet
The link must start with https://|Le lien doit commencer par https://
Could not connect|Connexion impossible
Could not reach the calendar|Impossible de joindre le calendrier
The calendar answered {}|Le calendrier a répondu {1}
This calendar is too large|Ce calendrier est trop volumineux
This link is not an iCal calendar|Ce lien n’est pas un calendrier iCal
Remove a calendar first|Retirez d’abord un calendrier
Meeting|Réunion
Answer permission requests in the island|Répondre aux demandes d’autorisation dans l’îlot
Read the command, then allow or deny it. Without an answer in one minute, Claude Code asks in the terminal.|Lisez la commande, puis autorisez-la ou refusez-la. Sans réponse en une minute, Claude Code pose la question dans le terminal.
Show my Claude limits|Afficher mes limites Claude
Runs in front of your status line and keeps it as it is. Needs a Pro or Max plan.|S’exécute devant votre ligne d’état et la conserve telle quelle. Nécessite un forfait Pro ou Max.
This status line type is not supported|Ce type de ligne d’état n’est pas pris en charge
Could not read ~/.claude/settings.json|Impossible de lire ~/.claude/settings.json
This is not a HoverDock backup|Ceci n’est pas une sauvegarde HoverDock
This backup is damaged|Cette sauvegarde est endommagée
Seek|Avancer dans la piste
Ready to listen?|Prêt à écouter ?
Play music in Spotify or another media app.|Lancez de la musique dans Spotify ou une autre application multimédia.
Open Spotify|Ouvrir Spotify
System volume|Volume du système
Mute or unmute system audio|Couper ou rétablir le son du système
Now playing|Lecture en cours
Pause|Pause
Play|Lire
Unknown|Inconnu
NET UP|ENVOI
NET DOWN|RÉCEPTION
Used|Utilisé
Free|Libre
{#} threads · {#}|{1} threads · {2}
{#}% in use|{1} % utilisés
3D engine utilisation|Utilisation du moteur 3D
{#} used · {#} free|{1} utilisés · {2} libres
Peak {#}|Pic {1}
Search processes…|Rechercher des processus…
Apps|Applications
All|Tout
Process|Processus
Loading processes…|Chargement des processus…
End task|Fin de tâche
Sure?|Sûr ?
System process|Processus système
Background process|Processus en arrière-plan
System process, cannot be ended|Processus système, impossible à arrêter
End every {} process|Arrêter tous les processus {=1}
No matching processes|Aucun processus correspondant
{#} processes · {#} apps|Processus : {1} · applications : {2}
just now|à l’instant
{#}m ago|il y a {1} min
{#}h ago|il y a {1} h
{#}d ago|il y a {1} j
January|Janvier
February|Février
March|Mars
April|Avril
May|Mai
June|Juin
July|Juillet
August|Août
September|Septembre
October|Octobre
November|Novembre
December|Décembre
January {#}|Janvier {1}
February {#}|Février {1}
March {#}|Mars {1}
April {#}|Avril {1}
May {#}|Mai {1}
June {#}|Juin {1}
July {#}|Juillet {1}
August {#}|Août {1}
September {#}|Septembre {1}
October {#}|Octobre {1}
November {#}|Novembre {1}
December {#}|Décembre {1}
Mon|lun.
Tue|mar.
Wed|mer.
Thu|jeu.
Fri|ven.
Sat|sam.
Sun|dim.
Today|Aujourd’hui
Tomorrow|Demain
Yesterday|Hier
No priority|Sans priorité
Low|Basse
Medium|Moyenne
Add a task… try “Ship v2 !high tomorrow”|Ajoutez une tâche… essayez « Publier la v2 !haute demain »
Priority|Priorité
Due date|Échéance
Remove completed tasks|Supprimer les tâches terminées
List|Liste
Board|Tableau
Calendar|Calendrier
Upcoming|À venir
Overdue|En retard
Clear done|Effacer les terminées
Notes|Notes
Priority: {}|Priorité : {1}
Double-click to rename|Double-cliquez pour renommer
Change priority|Changer la priorité
Delete|Supprimer
Mark as not done|Marquer comme non terminée
Complete|Terminer
In progress|En cours
Focus on this task|Se concentrer sur cette tâche
Nothing completed yet|Rien de terminé pour l’instant
All clear|Tout est fait
Completed tasks show up here.|Les tâches terminées apparaissent ici.
Add a task above. Press Enter to save.|Ajoutez une tâche ci-dessus. Appuyez sur Entrée pour enregistrer.
To do|À faire
Doing|En réalisation
Drop tasks here|Déposez les tâches ici
Month|Mois
Week|Semaine
Nothing due. Type above to add a task for this day.|Aucune échéance. Saisissez ci-dessus pour ajouter une tâche à ce jour.
Quick notes. Saved as you type.|Notes rapides. Enregistrées pendant la saisie.
Saved|Enregistré
Saving…|Enregistrement…
{#} due today|Échéances aujourd’hui : {1}
Skip to the next phase|Passer à la phase suivante
Stop|Arrêter
Timer|Minuteur
Stopwatch|Chronomètre
No task|Aucune tâche
{#} min focused today|{1} min de concentration aujourd’hui
min focused today|min de concentration aujourd’hui
Focusing|En concentration
On a break|Pause en cours
Break|Repos
Resume|Reprendre
Add files|Ajouter des fichiers
Clear|Effacer
Drop files here|Déposez les fichiers ici
Drag anything onto the notch to keep it close. Drag it back out when you need it.|Glissez n’importe quoi sur l’encoche pour le garder à portée. Ressortez-le au besoin.
Show in folder|Afficher dans le dossier
Remove from shelf|Retirer de l’étagère
Folder|Dossier
Missing|Introuvable
Send to phone (QR)|Envoyer au téléphone (QR)
Could not share|Partage impossible
Scan with your phone's camera. Your phone must be on the same Wi-Fi. The link works for {} minutes.|Scannez avec l’appareil photo du téléphone, connecté au même réseau Wi-Fi. Le lien fonctionne pendant {1} minutes.
Search clipboard…|Rechercher dans le presse-papiers…
Pause recording|Suspendre la mémorisation
Resume recording|Reprendre la mémorisation
Clear history (keeps pinned)|Effacer l’historique (épinglés conservés)
Recording is paused. New copies are not saved.|La mémorisation est suspendue. Les nouvelles copies ne sont pas conservées.
No matches|Aucune correspondance
Nothing copied yet|Rien de copié pour l’instant
Try a different search.|Essayez une autre recherche.
Everything you copy appears here. Click an item to copy it again.|Tout ce que vous copiez apparaît ici. Cliquez sur un élément pour le recopier.
Copied|Copié
pinned|épinglé
Unpin|Désépingler
Pin|Épingler
Search installed apps…|Rechercher une application installée…
Links|Liens
Sites you open all the time|Les sites que vous ouvrez sans cesse
Drop an .exe or shortcut here to pin it|Déposez un .exe ou un raccourci ici pour l’épingler
Add app|Ajouter une application
Browse…|Parcourir…
Add|Ajouter
Run in a terminal or in the background|Exécuter dans un terminal ou en arrière-plan
Finding installed apps…|Recherche des applications installées…
No apps match “{}”. Use Browse… to pick any program.|Aucune application ne correspond à « {=1} ». Utilisez Parcourir… pour choisir un programme.
Add {#} apps|Ajouter la sélection ({1})
Applications|Applications
Drop a shortcut to pin|Déposez un raccourci à épingler
Quick links|Liens rapides
Add link|Ajouter un lien
Search apps, links and commands|Rechercher applications, liens et commandes
Clear search|Effacer la recherche
No matches. Try another name.|Aucun résultat. Essayez un autre nom.
Show less|Afficher moins
View all ({#})|Tout voir ({1})
Hide|Masquer
Show {#} hidden|Afficher les éléments masqués ({1})
background|arrière-plan
terminal|terminal
H {#}° L {#}°|Max {1}° Min {2}°
Weather unavailable|Météo indisponible
Weather unavailable ({})|Météo indisponible ({1})
Check weather settings|Vérifiez les réglages météo
Choose your city|Choisissez votre ville
Weather settings|Réglages météo
Set your city in Weather|Indiquez votre ville dans Météo
Feels like {#}°|Ressenti {1}°
Hide forecast|Masquer les prévisions
Show forecast|Afficher les prévisions
Clear sky|Ciel dégagé
Mostly clear|Plutôt dégagé
Partly cloudy|Partiellement nuageux
Overcast|Couvert
Fog|Brouillard
Drizzle|Bruine
Freezing drizzle|Bruine verglaçante
Rain|Pluie
Light rain|Pluie faible
Heavy rain|Forte pluie
Freezing rain|Pluie verglaçante
Snow|Neige
Light snow|Neige faible
Heavy snow|Fortes chutes de neige
Snow grains|Neige en grains
Showers|Averses
Rain showers|Averses de pluie
Heavy showers|Fortes averses
Snow showers|Averses de neige
Thunderstorm|Orage
Reading Claude Code transcripts…|Lecture des journaux Claude Code…
No Claude Code data found|Aucune donnée Claude Code trouvée
Usage appears here after you use Claude Code on this computer.|L’utilisation apparaît ici après avoir utilisé Claude Code sur cet ordinateur.
Tokens today|Tokens aujourd’hui
{#} responses · {#} session|Réponses : {1} · session : {2}
{#} responses · {#} sessions|Réponses : {1} · sessions : {2}
{#} responses|Réponses : {1}
Last 5 hours|5 dernières heures
Input|Entrée
Output|Sortie
Cache write|Écriture du cache
Cache read|Lecture du cache
Active: {}|Active : {1}
No active session|Aucune session active
Mostly {}|Surtout {1}
Filter by port or process…|Filtrer par port ou processus…
Address|Adresse
Loading…|Chargement…
No listening ports match.|Aucun port à l’écoute ne correspond.
Type a command, app, task or a sum…|Saisissez une commande, une application, une tâche ou un calcul…
navigate|naviguer
run|exécuter
Try “25*4”, “10 km to mi”, “!high Call mom tomorrow”|Essayez « 25*4 », « 10 km to mi », « !haute Appeler maman demain »
{} · Enter copies the result|{1} · Entrée copie le résultat
Calculator|Calculatrice
Convert|Convertir
Create|Créer
Open app|Ouvrir l’application
Due {}|Échéance : {1}
due {}|échéance : {1}
{} priority|Priorité : {1}
{} priority · due {}|Priorité : {1} · échéance : {2}
Open task|Ouvrir la tâche
Copy again|Copier à nouveau
New task|Nouvelle tâche
Add task “{}”|Ajouter la tâche « {=1} »
Run “{}”|Exécuter « {=1} »
In a new terminal|Dans un nouveau terminal
Search the web for “{}”|Rechercher « {=1} » sur le Web
Opens your browser|Ouvre votre navigateur
No results|Aucun résultat
Surprise me|Surprenez-moi
Add pictures|Ajouter des images
Recent|Récents
Built-in|Intégrés
My folder|Mon dossier
My pictures|Mes images
Painting wallpapers…|Création des fonds d’écran…
{#} picture|{1} image
{#} pictures|{1} images
Your pictures go here|Vos images vont ici
Click Add, or drop pictures right here.|Cliquez sur Ajouter ou déposez des images ici.
Nothing yet|Rien pour l’instant
Wallpapers you use show up here.|Les fonds d’écran utilisés apparaissent ici.
On desktop|Sur le bureau
Default|Par défaut
Browser|Navigateur
Editor|Éditeur
Game|Jeu
Gaming|Jeux
Development|Développement
Study|Études
Streaming|Diffusion
Tools|Outils
File shelf|Étagère de fichiers
Screenshot|Capture d’écran
Caffeine|Caféine
Now|Maintenant
Developer tools|Outils de développement
Battery|Batterie
Plugged in|Sur secteur
On battery|Sur batterie
{#}% · Plugged in|{1} % · Sur secteur
{#}% · On battery|{1} % · Sur batterie
Low battery|Batterie faible
Next meeting|Prochaine réunion
Enabled activity will appear here.|L’activité activée apparaîtra ici.
Notification history|Historique des notifications
No notifications this session.|Aucune notification pendant cette session.
Default microphone muted|Micro par défaut coupé
Default microphone unmuted|Micro par défaut réactivé
App volume|Volume des applications
Mute mic|Couper le micro
Unmute mic|Réactiver le micro
macOS has no volume control for single apps.|macOS ne permet pas de régler le volume d’une application seule.
No audio sessions on the default output.|Aucune session audio sur la sortie par défaut.
Launch together|Lancer ensemble
Resume notifications|Reprendre les notifications
Enable game mode|Activer le mode jeu
Open developer tools|Ouvrir les outils de développement
Start focus and open notes|Lancer la concentration et ouvrir les notes
Silence HoverDock alerts until resumed|Fait taire les alertes HoverDock jusqu’à la reprise
Launch|Lancer
Enter installed app names separated by commas. Each launch uses up to eight apps.|Saisissez les noms d’applications installées, séparés par des virgules. Chaque lancement ouvre jusqu’à huit applications.
Previous desktop|Bureau précédent
Next desktop|Bureau suivant
Refresh windows|Actualiser les fenêtres
Find a window|Trouver une fenêtre
All · {#}|Toutes · {1}
Pocketed · {#}|En poche · {1}
Pocketed|En poche
Restore|Restaurer
Pocket|Mettre en poche
No matching windows.|Aucune fenêtre correspondante.
No pocketed windows.|Aucune fenêtre en poche.
No other windows available.|Aucune autre fenêtre disponible.
Could not load windows. Try Refresh.|Impossible de charger les fenêtres. Essayez Actualiser.
File tools|Outils de fichiers
Add to shelf|Ajouter à l’étagère
Shelf & QR|Étagère et QR
Drop files onto the island or add them to your shelf.|Déposez des fichiers sur l’îlot ou ajoutez-les à votre étagère.
Image → WebP|Image → WebP
Fit 1280 px · PNG|Ajuster à 1280 px · PNG
Extract MP3|Extraire en MP3
Compress MP4|Compresser en MP4
ZIP archive|Archive ZIP
Processing…|Traitement en cours…
Created {}|{=1} créé
Output is saved next to the original and added to the shelf.|Le résultat est enregistré à côté de l’original et ajouté à l’étagère.
Upcoming meetings|Réunions à venir
Import .ics|Importer un .ics
Meeting title|Titre de la réunion
Enter a name and future time|Saisissez un nom et une heure future
Local reminders appear five minutes before each meeting.|Des rappels locaux apparaissent cinq minutes avant chaque réunion.
{} upcoming events imported · local and UTC dates only|Événements à venir importés : {1} · dates locales et UTC uniquement
Command · {}|Commande · {=1}
Workspace · {}|Espace de travail · {=1}
Macro · {}|Macro · {=1}
Wheel layout|Disposition de la roue
Starts at twelve o’clock, clockwise. Unedited profiles inherit your default wheel. Default initially follows pinned apps.|Commence à midi, dans le sens horaire. Les profils non modifiés reprennent votre roue par défaut. Au départ, celle-ci suit les applications épinglées.
Game processes|Processus de jeu
Macro name|Nom de la macro
Skip|Passer
Step {#}|Étape {1}
Macros|Macros
+ Step|+ Étape
Save sequence|Enregistrer la séquence
Choose a name and at least one step|Choisissez un nom et au moins une étape
Use a file under 1 MB|Utilisez un fichier de moins de 1 Mo
Error: Use a file under 1 MB|Erreur : utilisez un fichier de moins de 1 Mo
Build & commands|Compilation et commandes
Edit commands|Modifier les commandes
Add a build command in Developer tools.|Ajoutez une commande de compilation dans les outils de développement.
Run|Exécuter
Uses your saved command and work folder. Silent runs report completion in history.|Utilise votre commande enregistrée et le dossier de travail. Les exécutions silencieuses signalent leur fin dans l’historique.
Action extensions|Extensions d’actions
Import JSON|Importer un JSON
Laptop|Ordinateur portable
Processor|Processeur
{#} cores · {#} threads|{1} cœurs · {2} threads
Graphics|Carte graphique
Power plan|Mode d’alimentation
Custom settings|Réglages personnalisés
Your laptop's fan mode follows the profile above. For custom fan curves use the maker's app:|Le mode des ventilateurs suit le profil ci-dessus. Pour des courbes personnalisées, utilisez l’application du fabricant :
Windows has no standard way to set fan speeds on this laptop|Windows n’offre aucun moyen standard de régler la vitesse des ventilateurs sur ce portable
Installed · open|Installée · ouvrir
Made for {} PCs · get it|Conçue pour les PC {=1} · l’obtenir
Free & open source · works with most PCs|Gratuit et open source · compatible avec la plupart des PC
Graphics card fan curve · free|Courbe du ventilateur graphique · gratuit
CPU cooling and clocks|Refroidissement et fréquences du processeur
Windows power mode|Mode d’alimentation Windows
ASUS fan profile|Profil de ventilation ASUS
Lenovo fan profile|Profil de ventilation Lenovo
CPU load|Charge CPU
GPU temp|Temp. GPU
GPU fan|Ventilateur GPU
GPU power|Puissance GPU
Temperature and fan readings appear here for NVIDIA graphics cards.|La température et le ventilateur des cartes graphiques NVIDIA s’affichent ici.
no shortcut|aucun raccourci
Recorder component missing|Composant d’enregistrement manquant
Starting…|Démarrage…
Stop & save|Arrêter et enregistrer
Recording · {#}|Enregistrement · {1}
Encoded with {}|Encodé avec {=1}
No clips yet|Aucun clip pour l’instant
Turn on Instant Replay and press {} after something cool happens.|Activez la relecture instantanée et appuyez sur {1} après un moment marquant.
Copy, then paste into Discord, WhatsApp or a folder|Copiez, puis collez dans Discord, WhatsApp ou un dossier
Rename|Renommer
Delete (moves to Recycle Bin)|Supprimer (vers la Corbeille)
Clip|Clip
Recording|Enregistrement
Click again to delete|Cliquez à nouveau pour supprimer
Click again|Cliquez à nouveau
Scan with your phone|Scannez avec votre téléphone
Your phone must be on the same Wi-Fi. The link works for {} minutes.|Votre téléphone doit être sur le même réseau Wi-Fi. Le lien fonctionne pendant {1} minutes.
{} is already used by another app. Pick a different shortcut.|{1} est déjà utilisé par une autre application. Choisissez un autre raccourci.
Press keys…|Appuyez sur des touches…
Use a modifier like Alt or Ctrl, or an F key.|Utilisez un modificateur comme Alt ou Ctrl, ou une touche F.
Use a modifier like Ctrl or Alt, or an F key.|Utilisez un modificateur comme Ctrl ou Alt, ou une touche F.
A voice installed on this {}, pitched up a little|Une voix installée sur cet ordinateur, un peu plus aiguë
Groq has no voice of its own, so a {} voice is used|Groq n’a pas de voix propre, une voix {1} est donc utilisée
Set up|Configurer
Paste your {} API key|Collez votre clé API {=1}
Get a {}key ↗|Obtenir une clé ↗
free|gratuit
Paid|Payant
Recommended|Recommandé
In use|En service
Key {}|Clé {1}
Not connected|Non connecté
Use this|Utiliser celui-ci
Forget key|Oublier la clé
Checking…|Vérification…
Checking for updates…|Recherche de mises à jour…
You're up to date|Vous êtes à jour
You're up to date · checked at {}|Vous êtes à jour · vérifié à {1}
Downloading version {} · {}%|Téléchargement de la version {1} · {2} %
Version {} is ready to install|La version {1} est prête à être installée
Could not check for updates: {}|Impossible de rechercher les mises à jour : {1}
Microsoft Store keeps this version up to date|Le Microsoft Store tient cette version à jour
Updates disabled for this build|Mises à jour désactivées pour cette version
Update server answered {#}|Le serveur de mise à jour a répondu {1}
The update is not signed by HoverDock, so it was not downloaded|La mise à jour n’est pas signée par HoverDock, elle n’a donc pas été téléchargée
The download was damaged. It will be tried again later.|Le téléchargement est endommagé. Il sera retenté plus tard.
Open source|Open source
Local models|Modèles locaux
Added|Ajouté
Custom AI|IA personnalisée
Any command: a script, an API client, another CLI…|Toute commande : un script, un client d’API, une autre CLI…
Any tool|N’importe quel outil
HoverDock can add its hooks to Claude Code for you. Your existing hooks are kept and a backup is made.|HoverDock peut ajouter ses hooks à Claude Code pour vous. Vos hooks existants sont conservés et une sauvegarde est créée.
Enable|Activer
Disable|Désactiver
Codex runs a program when a turn finishes. Add this line to|Codex lance un programme à la fin de chaque tour. Ajoutez cette ligne à
Start Aider with a notification command:|Démarrez Aider avec une commande de notification :
My AI|Mon IA
Any tool that can run a command when it finishes (a hook, a script, a Makefile) can notify HoverDock. Change the name to whatever you like; add|Tout outil capable d’exécuter une commande à la fin (hook, script, Makefile) peut prévenir HoverDock. Remplacez le nom comme vous voulez ; ajoutez
to show your own message.|pour afficher votre propre message.
When it finishes|À la fin
When it needs you|Quand il a besoin de vous
Send a test notification|Envoyer une notification d’essai
Enabled. The notch tells you when Claude Code is done or needs you|Activé. L’encoche vous prévient quand Claude Code a terminé ou a besoin de vous
Not enabled|Non activé
Writes hooks to {} (a backup is kept next to it).|Écrit les hooks dans {1} (une sauvegarde est conservée à côté).
Move up|Monter
Edit|Modifier
Edit command|Modifier la commande
No open tasks.|Aucune tâche ouverte.
No open tasks|Aucune tâche ouverte
Keep awake is on|Maintien éveillé activé
Muted|Son coupé
Unmute|Rétablir le son
No blur or decorative motion. Easiest on the processor and graphics card|Ni flou ni animations décoratives. Le plus léger pour le processeur et la carte graphique
Every effect on, even on a modest computer|Tous les effets, même sur un ordinateur modeste
Auto: Light on this computer {}|Auto : Léger sur cet ordinateur {1}
Auto: Smooth on this computer|Auto : Fluide sur cet ordinateur
Turned off after the graphics driver crashed. Switch it on to try again.|Désactivée après un plantage du pilote graphique. Réactivez-la pour réessayer.
empty|vide
Clean|Nettoyer
{#} found|Trouvés : {1}
Nothing to clean|Rien à nettoyer
Clean {#}|Nettoyer {1}
No startup apps found.|Aucune application au démarrage trouvée.
Set for all users. Change it in Task Manager (needs administrator).|Défini pour tous les utilisateurs. Modifiez-le dans le Gestionnaire des tâches (droits d’administrateur requis).
Tuning up…|Entretien en cours…
Clearing junk, freeing memory and refreshing DNS.|Suppression des fichiers inutiles, libération de la mémoire et actualisation du DNS.
Clearing junk and refreshing DNS.|Suppression des fichiers inutiles et actualisation du DNS.
All done|Tout est terminé
Freed {} of disk space and {} of memory.|{1} d’espace disque et {2} de mémoire libérés.
Freed {} of disk space.|{1} d’espace disque libérés.
Empty the Recycle Bin? This cannot be undone.|Vider la Corbeille ? Cette action est irréversible.
Cleaning…|Nettoyage…
Cleaned|Nettoyé
Memory freed|Mémoire libérée
{} given back to your apps.|{1} rendus à vos applications.
DNS refreshed|DNS actualisé
Sites that would not load may work now.|Les sites qui ne se chargeaient pas peuvent maintenant fonctionner.
Temporary files|Fichiers temporaires
Recycle Bin|Corbeille
Only on Windows|Uniquement sous Windows
On. Your taskbar floats in pills|Activé. Votre barre des tâches flotte en pastilles
Move left|Déplacer à gauche
Move right|Déplacer à droite
Remove from the island|Retirer de l’îlot
Add to the island|Ajouter à l’îlot
Lyrics|Paroles
Enable lyrics|Activer les paroles
Could not save the lyrics setting.|Impossible d’enregistrer le réglage des paroles.
Try again|Réessayer
Share the song title and artist with LRCLIB to follow along.|Partagez le titre et l’artiste avec LRCLIB pour suivre les paroles.
Finding lyrics…|Recherche des paroles…
Track changed.|Le morceau a changé.
Instrumental|Instrumental
No lyrics available for this track.|Aucune parole disponible pour ce morceau.
Lyrics unavailable for this track.|Paroles indisponibles pour ce morceau.
@Open {}|Ouvrir {1}
Island tab|Onglet de l’îlot
Start a 25 minute focus session|Lancer une session de concentration de 25 minutes
Pomodoro|Pomodoro
Turn off Keep Awake|Désactiver le maintien éveillé
Keep the Mac awake|Garder le Mac éveillé
Keep the PC awake|Garder le PC éveillé
Prevents sleep and screen off|Empêche la veille et l’extinction de l’écran
Mute HoverDock sounds|Couper les sons de HoverDock
Unmute HoverDock sounds|Réactiver les sons de HoverDock
Mute / unmute system volume|Couper / rétablir le volume du système
Save clip (Instant Replay)|Enregistrer le clip (relecture instantanée)
Saves the last moments of your screen|Enregistre les derniers instants de votre écran
Stop recording|Arrêter l’enregistrement
Start screen recording|Lancer l’enregistrement de l’écran
Screen + sound|Écran + son
Open clips|Ouvrir les clips
Open Clips|Ouvrir les clips
Opens HoverDock|Ouvre HoverDock
Fan & power profiles|Profils de ventilation et d’alimentation
Open the prompter|Ouvrir le prompteur
Scrolls your text under the camera|Fait défiler votre texte sous la caméra
Change theme|Changer de thème
All apps|Toutes les apps
started|démarré
done|terminé
running|en exécution
error|erreur
needs you|vous attend
starts soon|commence bientôt
{} · started|{1} · démarré
{} · done|{1} · terminé
{} · running|{1} · en exécution
{} · error|{1} · erreur
{} · needs you|{1} · vous attend
{} · starts soon|{1} · commence bientôt
OK|OK
Nothing playing|Aucune lecture
Open player|Ouvrir le lecteur
Up {#}h {#}m|Allumé depuis {1} h {2} min
Thinking|Réflexion
Thinking…|Réflexion…
Paused|En pause
Clock & agenda|Horloge et agenda
Controls|Contrôles
Keep at least one tab|Gardez au moins un onglet
On the island|Sur l’îlot
Available|Disponibles
Could not save tabs. Try again.|Impossible d’enregistrer les onglets. Réessayez.
Local history is full. Delete an old chat or disable saving.|L’historique local est plein. Supprimez une ancienne discussion ou désactivez l’enregistrement.
Checking providers…|Vérification des fournisseurs…
Cloud API · uses your key|API cloud · utilise votre clé
Add a key in Voice settings|Ajoutez une clé dans les réglages vocaux
Local · on this computer|Local · sur cet ordinateur
Start Ollama or install a model|Démarrez Ollama ou installez un modèle
Uses your CLI sign-in|Utilise votre connexion CLI
Install and sign in to {}|Installez {=1} et connectez-vous
Chats|Discussions
New chat|Nouvelle discussion
{} · Working|{1} · Traitement
{} · Working…|{1} · Traitement…
{} · Check reply|{1} · Vérifiez la réponse
{} is thinking…|{=1} réfléchit…
Select to copy|Sélectionner pour copier
Ask|Demander
What are you working on?|Sur quoi travaillez-vous ?
Ask a question or attach a text file for review.|Posez une question ou joignez un fichier texte à examiner.
Ask anything…   Shift + Enter for a new line|Posez votre question…   Maj + Entrée pour une nouvelle ligne
Ask anything… Shift + Enter for a new line|Posez votre question… Maj + Entrée pour une nouvelle ligne
Message|Message
Attach text · 24 KB|Joindre du texte · 24 KB
Plan|Plan
Graph|Graphe
Review code|Relire le code
Summarize|Résumer
Delete a chat to create another|Supprimez une discussion pour en créer une autre
New chat (Ctrl+N)|Nouvelle discussion (Ctrl+N)
Start a new chat to change providers|Démarrez une nouvelle discussion pour changer de fournisseur
Provider|Fournisseur
Attached text file|Fichier texte joint
Reply ready|Réponse prête
No reply|Aucune réponse
Stopped|Arrêté
Check Assistant|Vérifiez l’Assistant
Could not load Assistant. Reopen the tab to retry.|Impossible de charger l’Assistant. Rouvrez l’onglet pour réessayer.
Project name|Nom du projet
Save messages on this computer, unencrypted|Enregistre les messages sur cet ordinateur, sans chiffrement
Default model|Modèle par défaut
Local model|Modèle local
Save on this computer|Enregistrer sur cet ordinateur
Start Ollama|Démarrer Ollama
API keys|Clés API
Chat only · No automatic edits · Sends recent messages and the selected file to your provider.|Discussion seule · Aucune modification automatique · Envoie les messages récents et le fichier sélectionné à votre fournisseur.
Confirm delete|Confirmer la suppression
Use a text file up to 24 KB.|Utilisez un fichier texte de 24 KB maximum.
Select a UTF-8 text file.|Sélectionnez un fichier texte UTF-8.
Complete step|Terminer l’étape
Keep|Conserver
Discard|Abandonner
Copy patch|Copier le correctif
Copy code|Copier le code
No microphone|Aucun microphone
HoverDock was not allowed to use the microphone. Allow it in your system privacy settings.|HoverDock n’a pas été autorisé à utiliser le microphone. Autorisez-le dans les réglages de confidentialité du système.
Talk later|À plus tard
Dictating… speak freely|Dictée en cours… parlez librement
Talk to me. Press the shortcut again to stop.|Parlez-moi. Appuyez de nouveau sur le raccourci pour arrêter.
Stops when you pause. The clean text is typed where your cursor is.|S’arrête quand vous faites une pause. Le texte propre est saisi à l’emplacement du curseur.
Ask anything, or tell me what to do.|Posez une question ou dites-moi quoi faire.
Press the shortcut whenever you want to chat again.|Appuyez sur le raccourci dès que vous voulez rediscuter.
I didn't hear anything|Je n’ai rien entendu
Try again a little closer to the microphone.|Réessayez en vous rapprochant un peu du micro.
Cleaning it up…|Mise au propre…
HoverDock could not reach the AI. Try again.|HoverDock n’a pas pu joindre l’IA. Réessayez.
No answer came back. Try again.|Aucune réponse reçue. Réessayez.
Connect an AI to talk to me|Connectez une IA pour me parler
Free with a Google Gemini key. It takes a minute.|Gratuit avec une clé Google Gemini. Cela prend une minute.
Set up voice|Configurer la voix
Something went wrong|Un problème est survenu
Typed|Saisi
file|fichier
files|fichiers
Finished|Fini
Finished its task|A terminé sa tâche
Finished in {}|Terminé en {1}
Needs your attention|Requiert votre attention
Task finished|Tâche terminée
Exited with code {#}|Arrêt avec le code {1}
Open terminal|Ouvrir le terminal
Open desktop|Ouvrir le bureau
Mute app|Ignorer l’app
Translate|Traduire
Translating…|Traduction…
Translation copied|Traduction copiée
Text copied|Texte copié
Copy text|Copier le texte
Voice settings|Réglages vocaux
New notification|Nouvelle notification
Undo|Annuler l’action
No text found in that area|Aucun texte trouvé dans cette zone
Could not read the screen|Impossible de lire l’écran
Could not copy the text|Impossible de copier le texte
Select a smaller area|Sélectionnez une zone plus petite
Windows text recognition is not available. Add a language with OCR in Windows settings.|La reconnaissance de texte de Windows n’est pas disponible. Ajoutez une langue avec OCR dans les paramètres de Windows.
Add an API key in Voice settings first.|Ajoutez d’abord une clé API dans les réglages vocaux.
Response timed out.|Le délai de réponse a expiré.
Provider unreachable. Check the connection.|Fournisseur injoignable. Vérifiez la connexion.
Provider returned {}. Check the model, credentials and quota.|Le fournisseur a renvoyé {1}. Vérifiez le modèle, les identifiants et le quota.
Provider stopped the reply.|Le fournisseur a interrompu la réponse.
Connection interrupted|Connexion interrompue
Incomplete response. Please retry.|Réponse incomplète. Veuillez réessayer.
Empty response. Try another model.|Réponse vide. Essayez un autre modèle.
Another request is active.|Une autre requête est en cours.
Start Ollama first.|Démarrez d’abord Ollama.
Cannot start Ollama.|Impossible de démarrer Ollama.
Select an installed Ollama model.|Sélectionnez un modèle Ollama installé.
CLI not found. Install the provider, then reopen Assistant.|CLI introuvable. Installez le fournisseur, puis rouvrez l’Assistant.
Check {} sign-in, CLI version and model, then try again.|Vérifiez la connexion à {1}, la version de la CLI et le modèle, puis réessayez.
Could not find that terminal window|Impossible de trouver cette fenêtre de terminal
Opened in a new terminal|Ouvert dans un nouveau terminal
Could not open a terminal: {}|Impossible d’ouvrir un terminal : {1}
Running…|Exécution…
Break is over. Back to it!|La pause est finie. Au travail !
Time is up!|Le temps est écoulé !
Reminder|Rappel
Clean Links|Liens propres
Removed tracking from the copied link|Suivi retiré du lien copié
HoverDock update|Mise à jour de HoverDock
Version {} is ready. It installs the next time HoverDock restarts.|La version {1} est prête. Elle s’installera au prochain redémarrage de HoverDock.
Clip not saved|Clip non enregistré
Recording not saved|Enregistrement non sauvegardé
Clips shortcut taken|Raccourci des clips déjà pris
Recorder|Enregistreur
Instant Replay is off|La relecture instantanée est désactivée
Turn on Instant Replay in Clips to save the last moments with a shortcut.|Activez la relecture instantanée dans Clips pour enregistrer les derniers instants avec un raccourci.
Started · press {} again to stop|Démarré · appuyez de nouveau sur {1} pour arrêter
{} is used by another app. Choose a different one in Clips.|{1} est utilisé par une autre application. Choisissez-en un autre dans Clips.
Your desktop is already tidy|Votre bureau est déjà rangé
Only shortcuts and folders are left on it.|Il ne reste que des raccourcis et des dossiers.
Tidied {#} files|{1} fichiers rangés
Tidied {#} file|{1} fichier rangé
Sorted into {} on your desktop.|Classés dans {1} sur votre bureau.
Couldn't move the files|Impossible de déplacer les fichiers
They may be open in another app.|Ils sont peut-être ouverts dans une autre application.
Added {#} items to the shelf|Éléments ajoutés à l’étagère : {1}
Sent “{}” to your phone|« {=1} » envoyé sur votre téléphone
Could not launch {}|Impossible de lancer {=1}
{} started|{=1} a démarré
Bluetooth connected|Bluetooth connecté
Bluetooth unavailable|Bluetooth indisponible
Downloading|Téléchargement
Download complete|Téléchargement terminé
Conversion finished|Conversion terminée
Conversion already running|Une conversion est déjà en cours
Conversion failed. Check input format and codec.|Échec de la conversion. Vérifiez le format d’entrée et le codec.
Missing file|Fichier manquant
Select a shelf file|Sélectionnez un fichier de l’étagère
Select a media file|Sélectionnez un fichier multimédia
No Git repository in work folder|Aucun dépôt Git dans le dossier de travail
{} · {} changed|{1} · modifications : {2}
Desktop is clean|Le bureau est rangé
This is a test notification from HoverDock|Ceci est une notification d’essai de HoverDock
Notes are full. Make space in Tasks.|Les notes sont pleines. Libérez de la place dans Tâches.
Write a note first|Écrivez d’abord une note
Freezing fog|Brouillard givrant
Light drizzle|Bruine légère
Heavy drizzle|Forte bruine
Violent showers|Averses violentes
Thunderstorm, hail|Orage, grêle
Left behind by installers and apps|Laissés par les installations et les applications
Windows temp|Fichiers temporaires de Windows
The shared temp folder|Le dossier temporaire partagé
Crash reports|Rapports d’incident
Memory dumps from apps that crashed|Images mémoire des applications plantées
Browser caches|Caches des navigateurs
Chrome, Edge, Brave, Firefox. Sites load again from the web|Chrome, Edge, Brave, Firefox. Les sites se rechargent depuis le Web
Deleted files. Emptying it cannot be undone|Fichiers supprimés. Le vidage est irréversible
You|Vous
All users|Tous les utilisateurs
Startup folder|Dossier de démarrage
{#} tasks|Tâches : {1}
{#} left to review|{1} à examiner
All reviewed|Tout est examiné
Reset review|Réinitialiser l’examen
Change graph|Graphe des modifications
Completed|Achevé
Patch copied|Correctif copié
Clipboard unavailable|Presse-papiers indisponible
Add attachment|Ajouter une pièce jointe
Send message|Envoyer le message
Stop generating|Arrêter la génération
Context|Contexte
Total|Total
Turn on Instant Replay and press|Activez la relecture instantanée et appuyez sur
after something cool happens.|après un moment marquant.
Live|En direct
Import a card of saved actions. Example {"name":"Git","actions":["cmd:git","app:explorer"]}|Importer une carte d’actions enregistrées. Exemple {"name":"Git","actions":["cmd:git","app:explorer"]}
Answer your AI, see your day|Répondez à votre IA, voyez votre journée
Answer Claude Code from the island|Répondez à Claude Code depuis l’îlot
Read the command or file change, then allow or deny it without opening the terminal. Turn it on under AI & Developer.|Lisez la commande ou la modification de fichier, puis autorisez-la ou refusez-la sans ouvrir le terminal. Activez cette option dans IA et développement.
AI limit rings|Anneaux des limites d’IA
See how much of your Claude and Codex limits is left and when they reset.|Voyez ce qu’il reste de vos limites Claude et Codex, et quand elles se réinitialisent.
Show Windows notifications in the notch and open the app with one click. Off until you turn it on in Settings.|Affichez les notifications Windows dans l’encoche et ouvrez l’application d’un clic. Désactivé tant que vous ne l’activez pas dans Réglages.
Your own shortcuts|Vos propres raccourcis
Change, add or remove every keyboard shortcut under Settings, Shortcuts.|Modifiez, ajoutez ou supprimez chaque raccourci clavier dans Réglages, Raccourcis.
A cleaner look|Une présentation plus nette
Grouped settings with quick links, a tighter Home, and new volume, notification and permission views in the notch.|Réglages groupés avec liens rapides, accueil plus compact et nouvelles vues de volume, de notification et d’autorisation dans l’encoche.
Six languages|Six langues
English, Turkish, German, Spanish, French and Russian. HoverDock follows your system; change it under Settings, General.|Anglais, turc, allemand, espagnol, français et russe. HoverDock suit la langue du système ; changez-la dans Réglages, Général.
Add a Google or Outlook iCal link. The notch reminds you five minutes before a meeting, with a Join button.|Ajoutez un lien iCal Google ou Outlook. L’encoche vous prévient cinq minutes avant une réunion, avec un bouton Rejoindre.
Press Alt + Shift + T, drag over any text and it is copied. Translate it with your own AI key.|Appuyez sur Alt + Maj + T, faites glisser sur du texte et il est copié. Traduisez-le avec votre propre clé d’IA.
Prompter|Prompteur
Your text scrolls under the camera and stays hidden from screen sharing.|Votre texte défile sous la caméra et reste masqué lors du partage d’écran.
Brightness in the notch|La luminosité dans l’encoche
A short indicator when the brightness of a built-in screen changes.|Un court indicateur quand la luminosité d’un écran intégré change.
Backup and signed updates|Sauvegarde et mises à jour signées
Move your settings to another computer with one file. Updates now install only when signed by HoverDock.|Transférez vos réglages sur un autre ordinateur avec un seul fichier. Les mises à jour ne s’installent désormais que si elles sont signées par HoverDock.
!high|!haute
!medium|!moyenne
!low|!basse
today|aujourd'hui
tomorrow|demain
next week|semaine prochaine
Click a shortcut, then press the new keys. Backspace removes it, Esc cancels.|Cliquez sur un raccourci, puis appuyez sur les nouvelles touches. Retour arrière le supprime, Échap annule.
All shortcuts|Tous les raccourcis
Clips and Voice have their own shortcuts on their pages|Les clips et la voix ont leurs propres raccourcis sur leurs pages
Reset shortcuts|Réinitialiser les raccourcis
The wheel shortcut works in every app.|Le raccourci de la roue fonctionne dans toutes les applications.
Inside HoverDock, outside text fields. The wheel shortcut works in every app.|Dans HoverDock, hors des champs de texte. Le raccourci de la roue fonctionne dans toutes les applications.
Drag to reorder the eight slots.|Faites glisser pour réorganiser les huit emplacements.
Another app already uses these keys|Une autre application utilise déjà ces touches
These keys also type {} on your keyboard|Ces touches saisissent aussi {=1} sur votre clavier
HoverDock already uses these keys|HoverDock utilise déjà ces touches
This key cannot be used|Cette touche ne peut pas être utilisée
`;
if (typeof module !== 'undefined') module.exports = globalThis.HD_TEXT;
