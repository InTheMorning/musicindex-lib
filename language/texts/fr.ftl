# A French reader has not examined this draft (musicindex ADR 0162 R-LANG-6).
count-sat = { PLURAL($count) ->
    [one] { NUMBER($count) } sat
   *[other] { NUMBER($count) } sats
    }
count-track = { PLURAL($count) ->
    [one] { NUMBER($count) } piste
   *[other] { NUMBER($count) } pistes
    }
count-release = { PLURAL($count) ->
    [one] { NUMBER($count) } sortie
   *[other] { NUMBER($count) } sorties
    }
count-artist = { PLURAL($count) ->
    [one] { NUMBER($count) } artiste
   *[other] { NUMBER($count) } artistes
    }
sentences = { $first } { $second }
date-short = { $day } { $month ->
    [jan] janv.
    [feb] févr.
    [mar] mars
    [apr] avr.
    [may] mai
    [jun] juin
    [jul] juil.
    [aug] août
    [sep] sept.
    [oct] oct.
    [nov] nov.
   *[dec] déc.
    } { $year }
boost-failed = Le boost a échoué.
boost-no-payment = Aucun paiement n’a été envoyé.
boost-paid = { PLURAL($count) ->
    [one] Boost de { NUMBER($count) } sat envoyé.
   *[other] Boost de { NUMBER($count) } sats envoyé.
    }
boost-payments-failed = { PLURAL($failed) ->
    [one] { NUMBER($failed) } paiement sur { NUMBER($total) } a échoué.
   *[other] { NUMBER($failed) } paiements sur { NUMBER($total) } ont échoué.
    }
boost-payments-unknown = { PLURAL($count) ->
    [one] Le résultat de { NUMBER($count) } paiement n’est pas connu.
   *[other] Le résultat de { NUMBER($count) } paiements n’est pas connu.
    }
boost-retry = Renvoi : { $status }
boost-no-boost = Aucun boost.
boost-connect-wallet = Connectez un portefeuille.
boost-limit = { PLURAL($count) ->
    [one] Il ne reste que { NUMBER($count) } sat avant d’atteindre la limite quotidienne.
   *[other] Il ne reste que { NUMBER($count) } sats avant d’atteindre la limite quotidienne.
    }
boost-no-recipient = La piste n’a aucun destinataire.
boost-too-short = { PLURAL($count) ->
    [one] La piste a été lue pendant moins de { NUMBER($count) } seconde.
   *[other] La piste a été lue pendant moins de { NUMBER($count) } secondes.
    }
boost-never-release = Le boost automatique est désactivé pour cette sortie.
boost-never-station = Le boost automatique est désactivé pour cette station.
boost-song-paid-today = Ce morceau a déjà reçu un boost automatique aujourd’hui.
boost-heart-off = Le boost automatique est désactivé
boost-heart-off-release = Le boost automatique est désactivé pour cette sortie
boost-heart-off-station = Le boost automatique est désactivé pour cette station
boost-heart-no-recipient = Aucun boost automatique. Cette piste n’a aucun destinataire.
boost-heart-before = { PLURAL($sats) ->
    [one] { NUMBER($sats) } sat à la fin de ce morceau
   *[other] { NUMBER($sats) } sats à la fin de ce morceau
    }
boost-heart-before-with-time = { PLURAL($sats) ->
    [one] { NUMBER($sats) } sat à la fin de ce morceau, après { NUMBER($minutes) }:{ NUMBER($seconds) } d’écoute supplémentaire
   *[other] { NUMBER($sats) } sats à la fin de ce morceau, après { NUMBER($minutes) }:{ NUMBER($seconds) } d’écoute supplémentaire
    }
boost-heart-accessibility = { PLURAL($sats) ->
    [one] Le boost automatique envoie { NUMBER($sats) } sat à la fin de ce morceau.
   *[other] Le boost automatique envoie { NUMBER($sats) } sats à la fin de ce morceau.
    }
boost-heart-accessibility-with-time = Le boost automatique envoie { NUMBER($sats) } { PLURAL($sats) ->
    [one] sat
   *[other] sats
    } à la fin de ce morceau, après { NUMBER($seconds) } { PLURAL($seconds) ->
    [one] seconde
   *[other] secondes
    } d’écoute supplémentaire.
boost-heart-after = { PLURAL($sats) ->
    [one] { $title }, { NUMBER($sats) } sat. { $status }
   *[other] { $title }, { NUMBER($sats) } sats. { $status }
    }
boost-heart-after-with-recipients = { PLURAL($sats) ->
    [one] { $title }, { NUMBER($sats) } sat à { $recipients }. { $status }
   *[other] { $title }, { NUMBER($sats) } sats à { $recipients }. { $status }
    }
boost-history-failed = { PLURAL($count) ->
    [one] { NUMBER($count) } paiement sur { NUMBER($total) } a échoué
   *[other] { NUMBER($count) } paiements sur { NUMBER($total) } ont échoué
    }
boost-history-unknown = { PLURAL($count) ->
    [one] Le résultat n’est pas encore connu pour { NUMBER($count) } paiement sur { NUMBER($total) }
   *[other] Le résultat n’est pas encore connu pour { NUMBER($count) } paiements sur { NUMBER($total) }
    }
boost-history-confirmed = { PLURAL($total) ->
    [one] Paiement confirmé
   *[other] Les { NUMBER($total) } paiements sont confirmés
    }
boost-history-result-line = { $mark } { $result }
boost-history-part-confirmed = Confirmé
boost-history-part-failed = Échec
boost-history-part-unknown = Pas encore connu
boost-history-path-keysend = Keysend
boost-history-path-address = Adresse Lightning
boost-history-path-address-keysend = Adresse Lightning, keysend
boost-history-path-address-invoice = Adresse Lightning, facture
boost-history-wallet-error = Erreur du portefeuille { $code } : { $message }
boost-history-wallet-balance = Le solde du portefeuille est insuffisant pour ce paiement et sa réserve de frais.
boost-history-wallet-budget = Ce paiement dépasse le budget de la connexion au portefeuille.
boost-history-unsupported = Le portefeuille ne prend pas en charge ce paiement.
boost-history-invalid-response = La réponse du portefeuille n’était pas valide.
boost-history-not-sent = Le paiement n’a pas été envoyé.
boost-history-address-failed = La demande à l’adresse Lightning a échoué.
boost-route-node = Nœud Lightning
boost-route-address = Adresse Lightning
boost-route-shares = Parts : { NUMBER($shares) } sur { NUMBER($total) }
boost-route-fee-text = { $percent } du total
boost-route-recipients = Destinataires
boost-route-no-recipients = Aucun destinataire.
boost-route-fees = Frais
boost-route-no-fees = Aucuns frais.
boost-route-other = Autres
boost-route-name = { $name } { $percent }
boost-route-fee-name = { $name } { $percent } de frais
boost-route-more = { PLURAL($count) ->
    [one] { NUMBER($count) } autre { $percent }
   *[other] { NUMBER($count) } autres { $percent }
    }
boost-edit-amount = Saisissez un montant de { NUMBER($minimum) } à { NUMBER($maximum) } sats. { PLURAL($stored) ->
    [one] Le montant reste à { NUMBER($stored) } sat.
   *[other] Le montant reste à { NUMBER($stored) } sats.
    }
boost-edit-time = Saisissez une durée de { NUMBER($minimum) } à { NUMBER($maximum) } secondes. { PLURAL($stored) ->
    [one] La durée reste à { NUMBER($stored) } seconde.
   *[other] La durée reste à { NUMBER($stored) } secondes.
    }
boost-edit-limit = Saisissez une limite de { NUMBER($minimum) } à { NUMBER($maximum) } sats. { PLURAL($stored) ->
    [one] La limite reste à { NUMBER($stored) } sat.
   *[other] La limite reste à { NUMBER($stored) } sats.
    }
boost-edit-length = Utilisez au maximum { NUMBER($maximum) } caractères.
boost-send-button = { PLURAL($sats) ->
    [one] Envoyer { NUMBER($sats) } sat
   *[other] Envoyer { NUMBER($sats) } sats
    }
boost-unknown-episode-song = L’application ne peut pas payer ce morceau. Le boost paie seulement la part de l’émission.
boost-unpaid-own-recipients = L’application ne peut pas payer les destinataires de ce chapitre. Le boost paie seulement les frais de l’émission.
boost-nothing-to-pay = L’application ne peut payer aucun destinataire à ce moment de l’épisode.
boost-unpaid-part = { PLURAL($sats) ->
    [one] Non payé : { NUMBER($sats) } sat
   *[other] Non payé : { NUMBER($sats) } sats
    }
boost-routing-fee-estimate = Les frais de routage s’ajoutent : environ { NUMBER($fee) } { PLURAL($fee) ->
    [one] sat
   *[other] sats
    } pour { NUMBER($count) } { PLURAL($count) ->
    [one] paiement.
   *[other] paiements.
    }
boost-payments-footer = { PLURAL($sats) ->
    [one] Répartition de { NUMBER($sats) } sat pour « { $name } ».
   *[other] Répartition de { NUMBER($sats) } sats pour « { $name } ».
    }
boost-settings-on = { PLURAL($sats) ->
    [one] Activé, { NUMBER($sats) } sat
   *[other] Activé, { NUMBER($sats) } sats
    }
boost-settings-off = Désactivé
boost-override-release = Pour cette sortie
boost-override-station = Pour cette station
boost-override-never = Jamais
boost-override-default = Par défaut
boost-auto-boost-footer = Le montant, la limite quotidienne et la durée minimale de lecture sont dans Réglages du boost automatique.
boost-history-footer = L’application conserve les { NUMBER($count) } derniers boosts. Touchez un boost pour afficher chaque paiement.
boost-amount-range = Saisissez un montant de { NUMBER($minimum) } à { NUMBER($maximum) } sats.
wallet-not-connection = Ce code QR ne contient pas de lien de connexion à un portefeuille.
wallet-storage-failure = Rainbrook ne peut pas accéder à la connexion de portefeuille enregistrée.
wallet-relay-connection = Rainbrook ne peut pas se connecter au relais.
wallet-connected-alias = Connecté à { $alias }. { PLURAL($count) ->
    [one] { NUMBER($count) } méthode disponible.
   *[other] { NUMBER($count) } méthodes disponibles.
    }
wallet-connected = Connecté au portefeuille. { PLURAL($count) ->
    [one] { NUMBER($count) } méthode disponible.
   *[other] { NUMBER($count) } méthodes disponibles.
    }
wallet-needs-keysend = Ce portefeuille ne prend pas en charge keysend. Les paiements en continu nécessitent keysend.
wallet-no-info = Le portefeuille n’a pas publié ses informations. Vérifiez la connexion dans votre portefeuille.
wallet-unsupported-encryption = Le portefeuille utilise un chiffrement que Rainbrook ne prend pas en charge.
wallet-relay-rejected = Le relais n’a pas accepté la demande.
wallet-invalid-response = Rainbrook ne peut pas lire la réponse du portefeuille.
wallet-invalid-scheme = Ce lien n’est pas un lien Nostr Wallet Connect.
wallet-invalid-key = La clé du portefeuille dans le lien est incorrecte.
wallet-invalid-relay = Le lien doit contenir une adresse de relais sécurisée (wss).
wallet-invalid-secret = Le secret dans le lien est incorrect.
wallet-unsupported-payment = Le portefeuille ne prend pas en charge ce paiement.
wallet-error = Le portefeuille a renvoyé l’erreur { $code }.
wallet-timeout = Le portefeuille n’a pas répondu en { NUMBER($seconds) } secondes.
queue-end-stop = Arrêter
queue-end-play-station = Lire la station sélectionnée
queue-end-repeat-context = Répéter
queue-selected-count = { PLURAL($count) ->
    [one] { NUMBER($count) } sélectionnée
   *[other] { NUMBER($count) } sélectionnées
    }
player-source-formats = Formats
player-source-stream = Flux audio
player-source-alternate-stream = Autre flux audio
player-source-versions = Versions
player-source-quality = Qualité
player-source-usual-quality = Qualité habituelle
player-source-audio = Audio
player-source-video = Vidéo
player-source-height = { $height }p
player-source-bitrate = { NUMBER($rate) } kbit/s
player-drop-limit = Le réseau n’est pas revenu en { NUMBER($minutes) } minutes. Touchez Lire pour continuer.
player-stall-budget = { PLURAL($seconds) ->
    [one] Le flux audio n’a pas répondu en { NUMBER($seconds) } seconde. Vérifiez votre connexion, puis touchez Lire.
   *[other] Le flux audio n’a pas répondu en { NUMBER($seconds) } secondes. Vérifiez votre connexion, puis touchez Lire.
    }
player-could-not-play = Impossible de lire le flux audio. Vérifiez l’URL, la connexion réseau et le format du flux audio.
player-stream-ended = Le flux en direct est terminé. Touchez Lire pour vous reconnecter.
player-behind-live = { $duration } de retard sur le direct
player-songs = Morceaux
player-song-number = Morceau { NUMBER($number) } sur { NUMBER($total) }
player-spoken-seconds = { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    }
player-spoken-seconds-behind-live = { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    } de retard sur le direct
player-spoken-minutes = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    }
player-spoken-minutes-behind-live = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } de retard sur le direct
player-spoken-minutes-seconds = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    }
player-spoken-minutes-seconds-behind-live = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    } de retard sur le direct
player-spoken-hours = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    }
player-spoken-hours-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    } de retard sur le direct
player-spoken-hours-seconds = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    }
player-spoken-hours-seconds-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    } de retard sur le direct
player-spoken-hours-minutes = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    }
player-spoken-hours-minutes-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } de retard sur le direct
player-spoken-hours-minutes-seconds = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    }
player-spoken-hours-minutes-seconds-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } heure
   *[other] { NUMBER($hours) } heures
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } seconde
   *[other] { NUMBER($seconds) } secondes
    } de retard sur le direct
player-interrupted = Lecture interrompue
player-cannot-play = Impossible de lire le flux audio
player-waiting-for-network = En attente du réseau
player-no-station = Ajoutez une station dans Réglages
player-seek-spoken = { $position } sur { $duration }
stream-default-artist = Radio en direct
download-not-in-library = Pas dans la bibliothèque
download-in-library = Dans la bibliothèque
download-queued = En attente
download-queued-with-reason = { download-queued }, { $reason }
download-waits-for-wifi = En attente du Wi-Fi
download-music = Musique
download-auto-label = Téléchargement automatique
download-wifi-only = Wi-Fi uniquement
download-auto-music-help = Télécharge chaque parution et chaque piste que vous ajoutez à la bibliothèque.
download-auto-podcasts-help = Télécharge chaque épisode que vous ajoutez et les nouveaux épisodes de vos émissions enregistrées.
download-auto-off = Téléchargement automatique désactivé
download-auto-music = Téléchargement automatique : musique
download-auto-podcasts = Téléchargement automatique : podcasts
download-auto-on = Téléchargement automatique activé
download-downloaded = Téléchargé
download-failed = Échec du téléchargement
download-percent = Téléchargement, { NUMBER($percent) } pour cent
download-partly = { PLURAL($downloaded) ->
    [one] { NUMBER($downloaded) } sur { NUMBER($total) } téléchargée
   *[other] { NUMBER($downloaded) } sur { NUMBER($total) } téléchargées
    }
action-add-to-library = Ajouter à la bibliothèque
download-page-partly = Partiellement téléchargé
download-page-running = Téléchargement en cours
action-play-next = Lire ensuite
action-add-to-queue = Ajouter à la file d’attente
action-add-to-playlist = Ajouter à la playlist…
action-copy-rss-url = Copier l’URL RSS
action-remove-from-library = Retirer de la bibliothèque
action-download = Télécharger
action-remove-download = Supprimer le téléchargement
page-stop-downloads = { PLURAL($count) ->
    [one] Arrêter le téléchargement
   *[other] Arrêter les téléchargements
    }
action-remove-from-playlist = Retirer de la playlist
action-remove-from-up-next = Retirer
action-mark-heard = Marquer comme écouté
action-report = Signaler ce contenu
live-not-reviewed = Les émissions en direct ne sont pas vérifiées. Une émission peut avoir un contenu que son flux ne signale pas comme explicite.
action-report-concern = Signaler un problème de contenu
report-subject = Signalement : { $title }
report-title = { $kind } : { $title }
report-podcast = Podcast
report-live-item = Élément en direct
report-feed-guid = GUID du flux : { $guid }
report-track-guid = GUID de la piste : { $guid }
report-app-version = Version de l’application : { $version }
report-reason = Motif :
information-fee-percentage = { $percent } de frais
information-fee-note = { PLURAL($count) ->
    [one] Frais : { $fees }. Le paiement comprend ces frais.
   *[other] Frais : { $fees }. Le paiement comprend ces frais.
    }
information-title = Informations
information-links = Liens
information-payments = Paiements
information-credits = Crédits
information-from-release = De la sortie
information-publisher-note = Ces paiements vont à ce flux. Chaque sortie a ses propres paiements.
information-empty = Aucune information.
information-no-recipient = Aucun destinataire indiqué.
information-type-not-stated = Type non indiqué
information-from-time = À partir de { $time }
information-remote-start = Début à { $time }
information-end = fin
information-feed-not-indexed = Flux non indexé
information-from-chapters = D’après les chapitres de l’épisode. { $state }
information-try-again = Réessayer
information-type = Type
information-custom-key = Clé personnalisée
information-custom-value = Valeur personnalisée
information-copy = Copier
information-value-time-splits = Partages de valeur minutés
info-listing = Fiche sur musicindex.org
info-rss = Flux RSS
info-open-release = Ouvrir la sortie
info-support-links = Liens de soutien
info-copy-stream = Copier l’URL du flux audio
info-edit-station = Modifier la station
info-website = Site web : { $name }
info-song = Morceau : { $name }
info-now-playing = En cours de lecture : { $name }
info-station = Station : { $name }
station-read-failed = Impossible de lire la liste de stations enregistrée.
station-next = Prochaine diffusion : { $start }
station-live-now = En direct
station-stream = Flux audio
station-stream-empty = Saisissez une URL de flux audio.
station-stream-invalid = Saisissez une URL de flux audio HTTP ou HTTPS complète.
station-stream-credentials = Utilisez une URL de flux audio sans nom d’utilisateur ni mot de passe.
station-stream-fragment = Retirez de l’URL du flux audio le fragment qui suit le caractère #.
station-alternate-empty = Saisissez l’URL d’un autre flux audio, ou laissez ce champ vide.
station-alternate-invalid = Saisissez une URL HTTP ou HTTPS complète pour l’autre flux audio.
station-alternate-credentials = Utilisez pour l’autre flux audio une URL sans nom d’utilisateur ni mot de passe.
station-alternate-fragment = Retirez de l’URL de l’autre flux audio le fragment qui suit le caractère #.
station-same-streams = L’autre flux audio doit être différent du flux audio.
station-track-info = Saisissez l’adresse correcte de la valeur en direct, ou laissez ce champ vide.
station-list-full = Supprimez d’abord une station. La liste contient déjà { NUMBER($count) } stations.
page-explicit-hidden = Le contenu explicite est masqué.
page-incomplete-tracks = La liste complète des pistes n’est pas disponible.
page-no-playable-tracks = Cette sortie n’a aucune piste lisible.
play-block-explicit-setting = Le contenu explicite est désactivé dans les Réglages.
page-download-all = Tout télécharger
page-remove-all-downloads = Supprimer tous les téléchargements
page-following = Suivi
page-follow = Suivre
list-sort = Trier
list-view = Affichage
list-rows = Lignes
list-tiles = Vignettes
list-newest = Plus récents
list-oldest = Plus anciens
list-a-to-z = De A à Z
list-z-to-a = De Z à A
list-page-order = Ordre de la page
list-page-order-reversed = Ordre de la page, Inversé
list-options = Options de la liste
list-options-now = Options de la liste, actuellement { $state }
list-show = Afficher
list-all-releases = Toutes les sorties
list-downloaded-only = Téléchargées uniquement
list-private-feeds-only = Flux privés uniquement
list-shuffle = Aléatoire
list-clear = Effacer
list-select = Sélectionner
list-relevance = Pertinence
page-playlist-order = Inverser, actuellement Ordre de la playlist
page-playlist-order-reversed = Inverser, actuellement Ordre de la playlist, Inversé
page-track-order = Inverser, actuellement Ordre des pistes
page-track-order-reversed = Inverser, actuellement Ordre des pistes, Inversé
page-reverse = Inverser l’ordre
page-artist = Artiste
page-playlist = Playlist
page-updated-date = mise à jour en { $date }
page-episodes = { PLURAL($count) ->
    [one] { NUMBER($count) } épisode
   *[other] { NUMBER($count) } épisodes
    }
page-track-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } piste, { NUMBER($minutes) } min
   *[other] { NUMBER($count) } pistes, { NUMBER($minutes) } min
    }
page-track-hours = { PLURAL($count) ->
    [one] { NUMBER($count) } piste, { NUMBER($hours) } h
   *[other] { NUMBER($count) } pistes, { NUMBER($hours) } h
    }
page-track-hours-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } piste, { NUMBER($hours) } h { NUMBER($minutes) } min
   *[other] { NUMBER($count) } pistes, { NUMBER($hours) } h { NUMBER($minutes) } min
    }
page-episode-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } épisode, { NUMBER($minutes) } min
   *[other] { NUMBER($count) } épisodes, { NUMBER($minutes) } min
    }
page-episode-hours = { PLURAL($count) ->
    [one] { NUMBER($count) } épisode, { NUMBER($hours) } h
   *[other] { NUMBER($count) } épisodes, { NUMBER($hours) } h
    }
page-episode-hours-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } épisode, { NUMBER($hours) } h { NUMBER($minutes) } min
   *[other] { NUMBER($count) } épisodes, { NUMBER($hours) } h { NUMBER($minutes) } min
    }
pill-remove-track = { PLURAL($count) ->
    [one] « { $title } » retiré
   *[other] { NUMBER($count) } pistes retirées
    }
pill-remove-release = { PLURAL($count) ->
    [one] « { $title } » retiré
   *[other] { NUMBER($count) } sorties retirées
    }
pill-remove-artist = { PLURAL($count) ->
    [one] « { $title } » retiré
   *[other] { NUMBER($count) } artistes retirés
    }
pill-remove-download = { PLURAL($count) ->
    [one] Téléchargement de « { $title } » supprimé
   *[other] { NUMBER($count) } téléchargements supprimés
    }
pill-remove-playlist = { PLURAL($count) ->
    [one] Playlist « { $title } » supprimée
   *[other] { NUMBER($count) } playlists supprimées
    }
pill-remove-station = { PLURAL($count) ->
    [one] Station « { $title } » supprimée
   *[other] { NUMBER($count) } stations supprimées
    }
pill-heard = Marqué comme écouté
pill-up-next-play = { PLURAL($count) ->
    [one] À lire ensuite
   *[other] { NUMBER($count) } pistes à lire ensuite
    }
pill-up-next-add = { PLURAL($count) ->
    [one] Ajouté à la file d’attente
   *[other] { NUMBER($count) } pistes ajoutées à la file d’attente
    }
pill-add-tracks = { PLURAL($count) ->
    [one] { NUMBER($count) } piste ajoutée à la bibliothèque
   *[other] { NUMBER($count) } pistes ajoutées à la bibliothèque
    }
pill-add-releases = { PLURAL($count) ->
    [one] { NUMBER($count) } sortie ajoutée à la bibliothèque
   *[other] { NUMBER($count) } sorties ajoutées à la bibliothèque
    }
pill-add-playlist = { PLURAL($count) ->
    [one] { NUMBER($count) } piste ajoutée à « { $title } »
   *[other] { NUMBER($count) } pistes ajoutées à « { $title } »
    }
pill-add-downloads = { PLURAL($count) ->
    [one] { NUMBER($count) } piste ajoutée aux téléchargements
   *[other] { NUMBER($count) } pistes ajoutées aux téléchargements
    }
pill-add-album = « { $title } » ajouté à la file d’attente
pill-undo-remove-all = Annuler la suppression
pill-undo = Annuler
push-bell-label = Notifications pour { $title }
push-bell-remove-label = Retirer les notifications pour { $title }
start-time-today = { $minutes ->
    [omit] Aujourd’hui { $clock }
   *[other] Aujourd’hui { $clock } · dans { NUMBER($minutes) } min
    }
start-time-tomorrow = Demain { $clock }
start-time-date = { $date } { $clock }
request-no-podcasts = Cet index n’a aucun podcast.
request-unavailable = musicindex n’est pas disponible
request-cannot-run-search = musicindex ne peut pas effectuer cette recherche
scope-releases = Sorties
scope-tracks = Pistes
scope-artists = Artistes
scope-backstage = Coulisses
scope-podcasts = Podcasts
kind-album = Album
release-section-albums = Albums et EP
release-section-singles = Singles

row-episode-minutes-left = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } min restante
   *[other] { NUMBER($minutes) } min restantes
    }
row-episode-hours-left = { PLURAL($hours) ->
    [one] { NUMBER($hours) } h restante
   *[other] { NUMBER($hours) } h restantes
    }
row-episode-hours-minutes-left = { NUMBER($hours) } h { NUMBER($minutes) } min restantes
row-episode-played = Écouté

release-filter-all = Tout
singles-count = { NUMBER($count) } singles
singles-open-count = { NUMBER($count) }+ singles
singles-play = Lire { NUMBER($count) } singles
singles-all-count = Les { NUMBER($count) } singles
singles-all = Tous les singles
singles-span = du { $from } au { $to }
singles-group-label = { $artist } : { NUMBER($count) } singles, { $dates }
singles-group-open-label = { $artist } : { NUMBER($count) } singles ou plus, { $dates }
kind-ep = EP
kind-single = Single
link-label-confirmed = Confirmé
link-label-role-from-release = Rôle selon la sortie
link-label-claim = Revendication
link-label-name = Nom
link-help-confirmed = Les deux flux se désignent l’un l’autre et indiquent ce rôle.
link-help-role-from-release = Les deux flux se désignent l’un l’autre. Le rôle vient de la sortie.
link-help-claim = Un seul flux désigne l’autre. Le lien reste à confirmer par l’autre flux.
link-help-name = Un nom seulement. Aucun flux n’est lié.
link-row-role-from-release = rôle variable
link-row-claim = revendication
link-row-name = nom
role-artist = Artiste
role-label = Label
role-hosting = Éditeur
role-curator = Curateur
role-producer = Producteur
role-host = Animateur
role-author = Auteur
role-network = Réseau
role-sponsor = Sponsor
row-feed = Flux
count-playlist = { PLURAL($count) ->
    [one] { NUMBER($count) } playlist
   *[other] { NUMBER($count) } playlists
    }
row-unknown-artist = Artiste inconnu
row-playlist = Playlist
row-unknown-song = Morceau inconnu
row-track-not-indexed = Piste non indexée
row-track = Piste
row-artist-name = Nom d’artiste
row-show = Émission
row-episode = Épisode
row-release = Sortie
private-feed-error-unreadable = Cette adresse ne donne pas un flux que Rainbrook peut lire. Vérifiez que vous avez copié l’URL du flux, et non celle de la page web.
private-feed-error-no-medium = Ce flux n’indique pas de quel type de flux il s’agit. Demandez à son éditeur d’ajouter une balise podcast:medium.
private-feed-error-no-audio-enclosure = Ce flux ne contient aucun audio à lire.
private-feed-error-network = Rainbrook ne peut pas accéder à cette adresse. Vérifiez la connexion réseau et réessayez.
private-feed-error-status = Le serveur n’a pas renvoyé ce flux. Vérifiez que l’URL du flux est correcte, ou réessayez plus tard.
private-feed-mark = Privé
private-feed-alert = Rainbrook ne peut pas ajouter ce flux
private-feed-untitled = Flux sans titre
library-new-heading-today = Aujourd’hui
library-new-heading-this-week = Cette semaine
library-new-heading-earlier = Plus tôt
library-new-track-in = Nouvelle piste dans { $release }
library-new-playlist-from = Nouvelle playlist de { $curator }
library-new-accessibility = { $title }, { $subtitle }, Nouveauté
library-new-track-count = { PLURAL($count) ->
    [one] { NUMBER($count) } nouvelle piste
   *[other] { NUMBER($count) } nouvelles pistes
    }
library-new-item-count = { PLURAL($count) ->
    [one] { NUMBER($count) } nouvel élément
   *[other] { NUMBER($count) } nouveaux éléments
    }
library-playlist-section-yours = Vos playlists
library-playlist-section-curators = Curateurs que vous suivez
library-playlist-section-public-list = Playlists publiques
search-field-artist-values = un nom d’artiste
search-field-artist-description = L’artiste de la piste ou de l’album
search-field-artist-placeholder = nom d’artiste
search-field-title-values = un titre
search-field-title-description = Le titre de la piste ou de la sortie
search-field-title-placeholder = titre de la piste
search-field-release-values = un titre de sortie
search-field-release-description = Le titre de la sortie
search-field-release-placeholder = titre de la sortie
search-field-kind-description = Le type de sortie. Séparez plusieurs types par des virgules
search-field-in-description = Rechercher uniquement dans la bibliothèque ou dans l’index
search-field-date-values = une date ou un mois
search-field-after-description = Sortie à cette date ou après
search-field-before-description = Sortie à cette date ou avant
search-field-duration-description = La durée de la piste
search-field-host-values = un nom d’hôte
search-field-host-description = L’hôte de l’URL du flux
search-field-host-placeholder = nom d’hôte
search-field-role-description = Le rôle d’un flux d’éditeur
search-field-is-description = L’état de la piste dans la bibliothèque
search-field-playlist-values = un nom de playlist
search-field-playlist-description = Les pistes d’une playlist
search-field-playlist-placeholder = nom de la playlist
search-field-has-description = Un partage de valeur ou une image qui lui est propre
search-value-album = Une sortie avec de nombreuses pistes
search-value-ep = Une sortie courte
search-value-single = Une sortie avec une seule piste
search-value-playlist = Un flux de playlist
search-value-artist = Un flux d’artiste
search-value-label = Un flux de label
search-value-curator = Un flux de curateur
search-value-library = Uniquement la bibliothèque
search-value-index = Uniquement Music Index
search-value-downloaded = Toutes les pistes sont téléchargées
search-value-partial = Certaines pistes sont téléchargées
search-value-ready = Prête pour une émission
search-value-removed = Retirée de son flux
search-value-split = Un bloc de valeur avec des destinataires de paiement
search-value-image = Une image qui lui est propre
search-error-unknown-value = { $field } n’accepte pas la valeur { $value }. Utilisez l’une de ces valeurs : { $values }
search-error-one-value-only = { $field } accepte une seule valeur, par exemple { $example }
search-error-not-a-date = { $field } nécessite une date, par exemple { $example }
search-error-not-a-duration = duration: nécessite une comparaison ou un intervalle, par exemple { $example }
search-error-excluded-scope = in: n’accepte pas de -. Utilisez in:library ou in:index
search-error-not-a-host = host: nécessite un nom d’hôte sans schéma, chemin, port ni nom d’utilisateur
search-error-one-host-only = host: accepte un seul hôte. Utilisez -host: pour exclure un hôte
search-error-one-role-only = role: accepte un seul rôle. Utilisez -role: pour exclure un rôle
search-needs-word-title = Music Index a besoin d’un mot ou d’un champ pour lancer la recherche
search-needs-word-text = Ajoutez un mot, une expression ou un champ.
search-library-only-title = Cette recherche utilise un champ de la bibliothèque
search-library-only-text = Retirez is:, playlist:, has: ou in:library pour rechercher dans Music Index.
search-no-results-title = Aucun résultat
search-conflict-text = La recherche comporte deux restrictions incompatibles : la bibliothèque uniquement et Music Index uniquement. Retirez l’un des champs.
search-role-unavailable-title = Music Index ne permet pas encore de rechercher avec le champ role:
search-role-unavailable-text = Retirez le champ pour rechercher dans Music Index.
search-no-index-rows-text = Music Index ne donne aucun résultat pour ces champs.
search-cannot-run = Impossible d’effectuer cette recherche
search-unsupported-text = Retirez le - du champ.
search-exclusion-limit-text = Retirez un terme avec - pour rechercher dans Music Index.
search-exclusion-limit-title = Music Index accepte jusqu’à { NUMBER($count) } exclusions
search-scope-publisher-title = { PLURAL($count) ->
    [one] { $tokens } ne s’applique pas aux artistes et aux labels
   *[other] { $tokens } ne s’appliquent pas aux artistes et aux labels
    }
search-scope-publisher-text = { PLURAL($count) ->
    [one] Retirez le champ pour rechercher des artistes et des labels.
   *[other] Retirez les champs pour rechercher des artistes et des labels.
    }
search-scope-feed-title = { PLURAL($count) ->
    [one] { $tokens } ne s’applique pas aux sorties
   *[other] { $tokens } ne s’appliquent pas aux sorties
    }
search-scope-feed-text = { PLURAL($count) ->
    [one] Retirez le champ pour rechercher des sorties.
   *[other] Retirez les champs pour rechercher des sorties.
    }
search-scope-track-title = { PLURAL($count) ->
    [one] { $tokens } ne s’applique pas aux pistes
   *[other] { $tokens } ne s’appliquent pas aux pistes
    }
search-scope-track-text = { PLURAL($count) ->
    [one] Retirez le champ pour rechercher des pistes.
   *[other] Retirez les champs pour rechercher des pistes.
    }
search-scope-podcast-title = { PLURAL($count) ->
    [one] { $tokens } ne s’applique pas aux podcasts
   *[other] { $tokens } ne s’appliquent pas aux podcasts
    }
search-scope-podcast-text = { PLURAL($count) ->
    [one] Retirez le champ pour rechercher des podcasts.
   *[other] Retirez les champs pour rechercher des podcasts.
    }
search-unsupported-empty = Music Index ne peut pas encore appliquer cette recherche
search-unsupported-title = Music Index ne peut pas encore exclure { $tokens }
search-token-list = { $first } et { $last }
search-saved-positive-word = Le filtre enregistré ne peut pas utiliser « { $text } ». Ajoutez - devant pour le masquer.
search-saved-library-field = Le filtre enregistré ne peut pas utiliser { $token }
search-saved-playlist = Le filtre enregistré ne peut pas utiliser kind:playlist
search-saved-unsupported-exclusion = Le filtre enregistré ne peut pas exclure { $token }
search-saved-no-common-kind = Les termes kind: n’ont aucun type en commun
search-saved-no-catalog-kind = Les termes kind: ne donnent aucun filtre de catalogue
search-saved-not-full-host = Utilisez un nom d’hôte complet pour { $value }, par exemple wavlake.com
search-saved-partial = Cette liste n’applique pas { $tokens } du filtre enregistré

## Credit role and group names (musicindex ADR 0162 R-LANG-10).

credit-group-music = Musique
credit-role-band = Groupe
credit-role-vocalist = Vocaliste
credit-role-guitarist = Guitariste
credit-role-bassist = Bassiste
credit-role-drummer = Batterie
credit-role-keyboardist = Claviériste
credit-role-musician = Interprétation musicale
credit-group-creative-direction = Direction de création
credit-role-director = Réalisation
credit-role-assistant-director = Assistanat à la réalisation
credit-role-executive-producer = Production exécutive
credit-role-senior-producer = Production principale
credit-role-producer = Production
credit-role-associate-producer = Production associée
credit-role-development-producer = Production au développement
credit-role-creative-director = Direction créative
credit-group-cast = Distribution
credit-role-host = Animation
credit-role-co-host = Coanimation
credit-role-guest-host = Animation sur invitation
credit-role-guest = Invité / Invitée
credit-role-voice-actor = Voix
credit-role-narrator = Narration
credit-role-announcer = Présentation
credit-role-reporter = Journaliste
credit-group-writing = Écriture
credit-role-author = Texte
credit-role-editorial-director = Direction de la rédaction
credit-role-co-writer = Corédaction
credit-role-writer = Rédaction
credit-role-songwriter = Paroles et musique
credit-role-guest-writer = Rédaction sur invitation
credit-role-story-editor = Direction d’écriture
credit-role-managing-editor = Rédaction en chef
credit-role-script-editor = Conseil à la scénarisation
credit-role-script-coordinator = Coordination de scénario
credit-role-researcher = Documentaliste
credit-role-editor-writing = Révision
credit-role-fact-checker = Vérification des faits
credit-role-translator = Traduction
credit-role-transcriber = Transcription
credit-role-logger = Responsable du dérushage
credit-group-audio-production = Production audio
credit-role-studio-coordinator = Coordination de studio
credit-role-technical-director = Direction technique
credit-role-technical-manager = Responsable technique
credit-role-audio-engineer = Prise de son
credit-role-remote-recording-engineer = Prise de son à distance
credit-role-post-production-engineer = Postproduction
credit-group-audio-post-production = Postproduction audio
credit-role-audio-editor = Montage son
credit-role-sound-designer = Conception sonore
credit-role-foley-artist = Bruitage
credit-role-composer = Composition
credit-role-theme-music = Musique du générique
credit-role-music-production = Production musicale
credit-role-music-contributor = Contribution musicale
credit-group-administration = Administration
credit-role-production-coordinator = Coordination de production
credit-role-booking-coordinator = Responsable des invités
credit-role-production-assistant = Assistanat de production
credit-role-content-manager = Responsable des contenus
credit-role-marketing-manager = Responsable marketing
credit-role-sales-representative = Représentation commerciale
credit-role-sales-manager = Responsable des ventes
credit-group-visuals = Visuels
credit-role-graphic-designer = Graphiste
credit-role-cover-art-designer = Conception de la pochette
credit-group-community = Communauté
credit-role-social-media-manager = Responsable des réseaux sociaux
credit-group-misc = Divers
credit-role-consultant = Conseil
credit-role-intern = Stagiaire
credit-group-video-production = Production vidéo
credit-role-camera-operator = Caméra
credit-role-lighting-designer = Conception lumière
credit-role-camera-grip = Machiniste
credit-role-assistant-camera = Assistanat caméra
credit-group-video-post-production = Postproduction vidéo
credit-role-editor-video = Montage
credit-role-assistant-editor = Assistanat au montage

## Show Payment Options in the musicindex glossary
song-option-in-use = Vos réglages actuels
song-option-values = { EXACT($count) ->
    [0] Part du morceau : { $percent } %, sans frais
    [1] Part du morceau : { $percent } %, { $first } en frais
    [2] Part du morceau : { $percent } %, { $first } et { $second } en frais
   *[other] Part du morceau : { $percent } %, { NUMBER($count) } destinataires en frais
    }
song-option-other = Autres valeurs
song-apps-episode-fees-first = Frais d’abord
song-apps-episode-song-part-first = Part du morceau d’abord
song-apps-episode-no-song-payments = Aucun paiement des morceaux
song-apps-live-fees-first = Applications qui suivent le morceau en direct
song-apps-live-no-song-payments = Applications qui ne suivent pas le morceau en direct
song-fact-source-test = Testé le { $date }
song-fact-source-code = D’après le code du { $date }
song-fact-source-operator = Non testé, signalé le { $date }
song-fact-cut-kept = L’application garde { $percent } du boost.
song-fact-cut-added = L’application ajoute { $percent } pour elle-même en plus du boost.
song-fact-note-no-own-value-block = Lors du test, l’émission en direct n’avait pas ses propres paiements.
song-fact-note-auto-boost-pays-show = Un boost automatique paie les destinataires de l’émission.
song-fact-note-private-episode-pays-show = Un épisode privé paie les destinataires de l’émission.

## Row And Batch Payment Controls in the musicindex glossary
song-result-show-gets = L’émission reçoit
song-result-show = L’émission
song-result-song = Le morceau
song-result-own-values = Valeurs propres
song-result-while-song = Pendant ce morceau
song-result-while-selected-songs = Pendant chaque morceau sélectionné
song-result-pays-show = Paie les destinataires de l’émission
song-result-pays = { EXACT($count) ->
    [1] Paie { $first }
    [2] Paie { $first } et { $second }
    [3] Paie { $first }, { $second } et { $third }
   *[other] Paie { $first }, { $second } et { NUMBER($more) } autres
    }
own-recipients-apps-playback-time = Applications qui paient ces destinataires
own-recipients-apps-listener-selects = Applications qui paient ces destinataires quand l’auditeur les sélectionne
own-recipients-apps-show-recipients = Applications qui paient les destinataires de l’émission
