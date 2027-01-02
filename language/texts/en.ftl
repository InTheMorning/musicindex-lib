count-sat = { PLURAL($count) ->
    [one] { NUMBER($count) } sat
   *[other] { NUMBER($count) } sats
    }
count-track = { PLURAL($count) ->
    [one] { NUMBER($count) } track
   *[other] { NUMBER($count) } tracks
    }
count-release = { PLURAL($count) ->
    [one] { NUMBER($count) } release
   *[other] { NUMBER($count) } releases
    }
count-artist = { PLURAL($count) ->
    [one] { NUMBER($count) } artist
   *[other] { NUMBER($count) } artists
    }
sentences = { $first } { $second }
date-short = { $month ->
    [jan] Jan
    [feb] Feb
    [mar] Mar
    [apr] Apr
    [may] May
    [jun] Jun
    [jul] Jul
    [aug] Aug
    [sep] Sep
    [oct] Oct
    [nov] Nov
   *[dec] Dec
    } { $day }, { $year }
boost-failed = The boost failed.
boost-no-payment = No payment was sent.
boost-paid = { PLURAL($count) ->
    [one] Boosted { NUMBER($count) } sat.
   *[other] Boosted { NUMBER($count) } sats.
    }
boost-payments-failed = { PLURAL($total) ->
    [one] { NUMBER($failed) } of { NUMBER($total) } payment failed.
   *[other] { NUMBER($failed) } of { NUMBER($total) } payments failed.
    }
boost-payments-unknown = { PLURAL($count) ->
    [one] The result of { NUMBER($count) } payment is not known.
   *[other] The result of { NUMBER($count) } payments is not known.
    }
boost-retry = Retry: { $status }
boost-no-boost = No boost.
boost-connect-wallet = Connect a wallet.
boost-limit = { PLURAL($count) ->
    [one] Only { NUMBER($count) } sat of the daily limit remains.
   *[other] Only { NUMBER($count) } sats of the daily limit remain.
    }
boost-no-recipient = The track has no recipient.
boost-too-short = { PLURAL($count) ->
    [one] The track played for less than { NUMBER($count) } second.
   *[other] The track played for less than { NUMBER($count) } seconds.
    }
boost-never-release = Auto-boost is off for this release.
boost-never-station = Auto-boost is off for this station.
boost-song-paid-today = This song got an auto-boost today.

boost-heart-off = Auto-boost is off
boost-heart-off-release = Auto-boost is off for this release
boost-heart-off-station = Auto-boost is off for this station
boost-heart-no-recipient = No auto-boost. This track has no recipient.
boost-heart-before = { PLURAL($sats) ->
    [one] { NUMBER($sats) } sat when this song ends
   *[other] { NUMBER($sats) } sats when this song ends
    }
boost-heart-before-with-time = { PLURAL($sats) ->
    [one] { NUMBER($sats) } sat when this song ends, after { NUMBER($minutes) }:{ NUMBER($seconds) } more
   *[other] { NUMBER($sats) } sats when this song ends, after { NUMBER($minutes) }:{ NUMBER($seconds) } more
    }
boost-heart-accessibility = { PLURAL($sats) ->
    [one] Auto-boost sends { NUMBER($sats) } sat when this song ends.
   *[other] Auto-boost sends { NUMBER($sats) } sats when this song ends.
    }
boost-heart-accessibility-with-time = Auto-boost sends { NUMBER($sats) } { PLURAL($sats) ->
    [one] sat
   *[other] sats
    } when this song ends, after { NUMBER($seconds) } more { PLURAL($seconds) ->
    [one] second.
   *[other] seconds.
    }
boost-heart-after = { PLURAL($sats) ->
    [one] { $title }, { NUMBER($sats) } sat. { $status }
   *[other] { $title }, { NUMBER($sats) } sats. { $status }
    }
boost-heart-after-with-recipients = { PLURAL($sats) ->
    [one] { $title }, { NUMBER($sats) } sat to { $recipients }. { $status }
   *[other] { $title }, { NUMBER($sats) } sats to { $recipients }. { $status }
    }

boost-history-failed = { PLURAL($total) ->
    [one] { NUMBER($count) } of { NUMBER($total) } payment failed
   *[other] { NUMBER($count) } of { NUMBER($total) } payments failed
    }
boost-history-unknown = { PLURAL($total) ->
    [one] { NUMBER($count) } of { NUMBER($total) } payment not known yet
   *[other] { NUMBER($count) } of { NUMBER($total) } payments not known yet
    }
boost-history-confirmed = { PLURAL($total) ->
    [one] Payment confirmed
   *[other] All { NUMBER($total) } payments confirmed
    }
boost-history-result-line = { $mark } { $result }
boost-history-part-confirmed = Confirmed
boost-history-part-failed = Failed
boost-history-part-unknown = Not known yet
boost-history-path-keysend = Keysend
boost-history-path-address = Lightning address
boost-history-path-address-keysend = Lightning address, keysend
boost-history-path-address-invoice = Lightning address, invoice
boost-history-wallet-error = Wallet error { $code }: { $message }
boost-history-wallet-balance = The wallet balance is too low for this payment and its fee reserve.
boost-history-wallet-budget = This payment is above the budget of the wallet connection.
boost-history-unsupported = The wallet does not support this payment.
boost-history-invalid-response = The wallet answer was not valid.
boost-history-not-sent = The payment was not sent.
boost-history-address-failed = The lightning address request failed.

boost-route-node = Lightning node
boost-route-address = Lightning address
boost-route-shares = Shares: { NUMBER($shares) } of { NUMBER($total) }
boost-route-fee-text = { $percent } of the total
boost-route-recipients = Recipients
boost-route-no-recipients = No recipients.
boost-route-fees = Fees
boost-route-no-fees = No fees.
boost-route-other = Other
boost-route-name = { $name } { $percent }
boost-route-fee-name = { $name } { $percent } fee
boost-route-more = { NUMBER($count) } more { $percent }

boost-edit-amount = Enter { NUMBER($minimum) } to { NUMBER($maximum) } sats. { PLURAL($stored) ->
    [one] The amount stays { NUMBER($stored) } sat.
   *[other] The amount stays { NUMBER($stored) } sats.
    }
boost-edit-time = Enter { NUMBER($minimum) } to { NUMBER($maximum) } seconds. { PLURAL($stored) ->
    [one] The time stays { NUMBER($stored) } second.
   *[other] The time stays { NUMBER($stored) } seconds.
    }
boost-edit-limit = Enter { NUMBER($minimum) } to { NUMBER($maximum) } sats. { PLURAL($stored) ->
    [one] The limit stays { NUMBER($stored) } sat.
   *[other] The limit stays { NUMBER($stored) } sats.
    }
boost-edit-length = Use a maximum of { NUMBER($maximum) } characters.

boost-send-button = { PLURAL($sats) ->
    [one] Send { NUMBER($sats) } sat
   *[other] Send { NUMBER($sats) } sats
    }
boost-unknown-episode-song = The app cannot pay this song. The boost pays only the part of the show.
boost-unpaid-own-recipients = The app cannot pay the recipients of this chapter. The boost pays only the fees of the show.
boost-nothing-to-pay = The app cannot pay any recipient at this time of the episode.
boost-unpaid-part = { PLURAL($sats) ->
    [one] Not paid: { NUMBER($sats) } sat
   *[other] Not paid: { NUMBER($sats) } sats
    }
boost-routing-fee-estimate = Routing fees are extra: about { NUMBER($fee) } { PLURAL($fee) ->
    [one] sat
   *[other] sats
    } for { NUMBER($count) } { PLURAL($count) ->
    [one] payment.
   *[other] payments.
    }
boost-payments-footer = { PLURAL($sats) ->
    [one] The split of { $name } for { NUMBER($sats) } sat.
   *[other] The split of { $name } for { NUMBER($sats) } sats.
    }
boost-settings-on = { PLURAL($sats) ->
    [one] On, { NUMBER($sats) } sat
   *[other] On, { NUMBER($sats) } sats
    }
boost-settings-off = Off
boost-override-release = For this release
boost-override-station = For this station
boost-override-never = Never
boost-override-default = Default
boost-auto-boost-footer = The amount, the daily limit and the minimum play time are in Auto-boost settings.
boost-history-footer = The app keeps the last { NUMBER($count) } boosts. A tap on a boost shows each payment.
boost-amount-range = Enter { NUMBER($minimum) } to { NUMBER($maximum) } sats.

wallet-not-connection = This QR code is not a wallet connection.
wallet-storage-failure = Rainbrook cannot access the saved wallet connection.
wallet-relay-connection = Rainbrook cannot connect to the relay.
wallet-connected-alias = Connected to { $alias }. { PLURAL($count) ->
    [one] { NUMBER($count) } method available.
   *[other] { NUMBER($count) } methods available.
    }
wallet-connected = Connected to the wallet. { PLURAL($count) ->
    [one] { NUMBER($count) } method available.
   *[other] { NUMBER($count) } methods available.
    }
wallet-needs-keysend = This wallet does not support keysend. Streaming payments need keysend.
wallet-no-info = The wallet did not publish its information. Examine the connection in your wallet.
wallet-unsupported-encryption = The wallet uses an encryption that Rainbrook does not support.
wallet-relay-rejected = The relay did not accept the request.
wallet-invalid-response = Rainbrook cannot read the response of the wallet.
wallet-invalid-scheme = This is not a Nostr Wallet Connect link.
wallet-invalid-key = The wallet key in the link is not correct.
wallet-invalid-relay = The link must contain a secure relay address (wss).
wallet-invalid-secret = The secret in the link is not correct.
wallet-unsupported-payment = The wallet does not support this payment.
wallet-error = The wallet returned the error { $code }.
wallet-timeout = The wallet did not answer in { NUMBER($seconds) } seconds.
queue-end-stop = Stop
queue-end-play-station = Play selected station
queue-end-repeat-context = Repeat
queue-selected-count = { PLURAL($count) ->
    [one] { NUMBER($count) } selected
   *[other] { NUMBER($count) } selected
    }
player-source-formats = Formats
player-source-stream = Stream
player-source-alternate-stream = Alternate stream
player-source-versions = Versions
player-source-quality = Quality
player-source-usual-quality = Usual quality
player-source-audio = Audio
player-source-video = Video
player-source-height = { $height }p
player-source-bitrate = { NUMBER($rate) } kbps
player-drop-limit = The network did not come back within { NUMBER($minutes) } minutes. Tap Play to continue.
player-stall-budget = { PLURAL($seconds) ->
    [one] The stream did not respond within { NUMBER($seconds) } second. Check your connection, then tap Play.
   *[other] The stream did not respond within { NUMBER($seconds) } seconds. Check your connection, then tap Play.
    }
player-could-not-play = The stream could not play. Check the URL, network connection, and stream format.
player-stream-ended = The live stream ended. Tap Play to connect again.
player-behind-live = { $duration } behind live
player-songs = Songs
player-song-number = Song { NUMBER($number) } of { NUMBER($total) }
player-spoken-seconds = { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    }
player-spoken-seconds-behind-live = { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    } behind live
player-spoken-minutes = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    }
player-spoken-minutes-behind-live = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } behind live
player-spoken-minutes-seconds = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    }
player-spoken-minutes-seconds-behind-live = { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    } behind live
player-spoken-hours = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    }
player-spoken-hours-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    } behind live
player-spoken-hours-seconds = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    }
player-spoken-hours-seconds-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    } behind live
player-spoken-hours-minutes = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    }
player-spoken-hours-minutes-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } behind live
player-spoken-hours-minutes-seconds = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    }
player-spoken-hours-minutes-seconds-behind-live = { PLURAL($hours) ->
    [one] { NUMBER($hours) } hour
   *[other] { NUMBER($hours) } hours
    } { PLURAL($minutes) ->
    [one] { NUMBER($minutes) } minute
   *[other] { NUMBER($minutes) } minutes
    } { PLURAL($seconds) ->
    [one] { NUMBER($seconds) } second
   *[other] { NUMBER($seconds) } seconds
    } behind live
player-interrupted = Playback interrupted
player-cannot-play = Cannot play the stream
player-waiting-for-network = Waiting for the network
player-no-station = Add a station in Settings
player-seek-spoken = { $position } of { $duration }
stream-default-artist = Live radio
download-not-in-library = Not in Library
download-in-library = In Library
download-queued = Queued
download-queued-with-reason = { download-queued }, { $reason }
download-waits-for-wifi = Waits for Wi-Fi
download-music = Music
download-auto-label = Auto-download
download-wifi-only = Wi-Fi only
download-auto-music-help = Downloads each release and track that you add to the Library.
download-auto-podcasts-help = Downloads each episode that you add, and new episodes of your saved shows.
download-auto-off = Auto-download off
download-auto-music = Auto-download: Music
download-auto-podcasts = Auto-download: Podcasts
download-auto-on = Auto-download on
download-downloaded = Downloaded
download-failed = Download failed
download-percent = Downloading, { NUMBER($percent) } percent
download-partly = { NUMBER($downloaded) } of { NUMBER($total) } downloaded
action-add-to-library = Add to Library
download-page-partly = Partly downloaded
download-page-running = Downloading
action-play-next = Play Next
action-add-to-queue = Add to Queue
action-add-to-playlist = Add to Playlist…
action-copy-rss-url = Copy RSS URL
action-remove-from-library = Remove from Library
action-download = Download
action-remove-download = Remove Download
page-stop-downloads = { PLURAL($count) ->
    [one] Stop Download
   *[other] Stop Downloads
    }
action-remove-from-playlist = Remove from Playlist
action-remove-from-up-next = Remove
action-mark-heard = Mark as Heard
action-report = Report This Content
live-not-reviewed = Live shows are not reviewed. A show can have content that its feed does not mark as explicit.
action-report-concern = Report a Content Concern
report-subject = Report: { $title }
report-title = { $kind }: { $title }
report-podcast = Podcast
report-live-item = Live Item
report-feed-guid = Feed GUID: { $guid }
report-track-guid = Track GUID: { $guid }
report-app-version = App version: { $version }
report-reason = Reason:
information-fee-percentage = { $percent } fee
information-fee-note = { PLURAL($count) ->
    [one] Fee: { $fees }. The payment includes the fee.
   *[other] Fees: { $fees }. The payment includes the fees.
    }
information-title = Information
information-links = Links
information-payments = Payments
information-credits = Credits
information-from-release = From the release
information-publisher-note = These payments go to this feed. Each release has its own payments.
information-empty = No information.
information-no-recipient = No recipient listed.
information-type-not-stated = Type not stated
information-from-time = From { $time }
information-remote-start = Starts at { $time }
information-end = end
information-feed-not-indexed = Feed not indexed
information-from-chapters = From the episode chapters. { $state }
information-try-again = Try Again
information-type = Type
information-custom-key = Custom key
information-custom-value = Custom value
information-copy = Copy
information-value-time-splits = Value Time Splits
info-listing = Listing on musicindex.org
info-rss = RSS feed
info-open-release = Open Release
info-support-links = Support links
info-copy-stream = Copy Stream URL
info-edit-station = Edit Station
info-website = Website: { $name }
info-song = Song: { $name }
info-now-playing = Now playing: { $name }
info-station = Station: { $name }

station-read-failed = The stored station list cannot be read.
station-next = Next: { $start }
station-live-now = Live now
station-stream = Stream
station-stream-empty = Enter a stream URL.
station-stream-invalid = Enter a complete HTTP or HTTPS stream URL.
station-stream-credentials = Use a stream URL without a username or password.
station-stream-fragment = Remove the fragment after the # character from the stream URL.
station-alternate-empty = Enter an alternate stream URL, or leave it empty.
station-alternate-invalid = Enter a complete HTTP or HTTPS alternate stream URL.
station-alternate-credentials = Use an alternate stream URL without a username or password.
station-alternate-fragment = Remove the fragment after the # character from the alternate stream URL.
station-same-streams = The alternate stream must be different from the stream.
station-track-info = Enter a correct live value address, or leave the live value address empty.
station-list-full = Delete a station first. The list already has { NUMBER($count) } stations.
page-explicit-hidden = Explicit content is hidden.
page-incomplete-tracks = The full track list is not available.
page-no-playable-tracks = This release has no tracks that can play.
play-block-explicit-setting = Explicit content is off in Settings.
page-download-all = Download All
page-remove-all-downloads = Remove All Downloads
page-following = Following
page-follow = Follow
list-sort = Sort
list-view = View
list-rows = Rows
list-tiles = Tiles
list-newest = Newest
list-oldest = Oldest
list-a-to-z = A to Z
list-z-to-a = Z to A
list-page-order = Page Order
list-page-order-reversed = Page Order, Reversed
list-options = List Options
list-options-now = List Options, now { $state }
list-show = Show
list-all-releases = All releases
list-downloaded-only = Downloaded only
list-private-feeds-only = Private feeds only
list-shuffle = Shuffle
list-clear = Clear
list-select = Select
list-relevance = Relevance
page-playlist-order = Reverse, now Playlist Order
page-playlist-order-reversed = Reverse, now Playlist Order, Reversed
page-track-order = Reverse, now Track Order
page-track-order-reversed = Reverse, now Track Order, Reversed
page-reverse = Reverse order
page-artist = Artist
page-playlist = Playlist
page-updated-date = updated { $date }
page-episodes = { PLURAL($count) ->
    [one] { NUMBER($count) } episode
   *[other] { NUMBER($count) } episodes
    }
page-track-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } track, { NUMBER($minutes) } min
   *[other] { NUMBER($count) } tracks, { NUMBER($minutes) } min
    }
page-track-hours = { PLURAL($count) ->
    [one] { NUMBER($count) } track, { NUMBER($hours) } h
   *[other] { NUMBER($count) } tracks, { NUMBER($hours) } h
    }
page-track-hours-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } track, { NUMBER($hours) } h { NUMBER($minutes) } min
   *[other] { NUMBER($count) } tracks, { NUMBER($hours) } h { NUMBER($minutes) } min
    }
page-episode-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } episode, { NUMBER($minutes) } min
   *[other] { NUMBER($count) } episodes, { NUMBER($minutes) } min
    }
page-episode-hours = { PLURAL($count) ->
    [one] { NUMBER($count) } episode, { NUMBER($hours) } h
   *[other] { NUMBER($count) } episodes, { NUMBER($hours) } h
    }
page-episode-hours-minutes = { PLURAL($count) ->
    [one] { NUMBER($count) } episode, { NUMBER($hours) } h { NUMBER($minutes) } min
   *[other] { NUMBER($count) } episodes, { NUMBER($hours) } h { NUMBER($minutes) } min
    }
pill-remove-track = { PLURAL($count) ->
    [one] Removed "{ $title }"
   *[other] Removed { NUMBER($count) } tracks
    }
pill-remove-release = { PLURAL($count) ->
    [one] Removed "{ $title }"
   *[other] Removed { NUMBER($count) } releases
    }
pill-remove-artist = { PLURAL($count) ->
    [one] Removed "{ $title }"
   *[other] Removed { NUMBER($count) } artists
    }
pill-remove-download = { PLURAL($count) ->
    [one] Removed the download of "{ $title }"
   *[other] Removed { NUMBER($count) } downloads
    }
pill-remove-playlist = { PLURAL($count) ->
    [one] Deleted "{ $title }"
   *[other] Deleted { NUMBER($count) } playlists
    }
pill-remove-station = { PLURAL($count) ->
    [one] Deleted "{ $title }"
   *[other] Deleted { NUMBER($count) } stations
    }
pill-heard = Marked as heard
pill-up-next-play = { PLURAL($count) ->
    [one] Plays next
   *[other] { NUMBER($count) } tracks play next
    }
pill-up-next-add = { PLURAL($count) ->
    [one] Added to Queue
   *[other] Added { NUMBER($count) } tracks to Queue
    }
pill-add-tracks = { PLURAL($count) ->
    [one] Added { NUMBER($count) } track to Library
   *[other] Added { NUMBER($count) } tracks to Library
    }
pill-add-releases = { PLURAL($count) ->
    [one] Added { NUMBER($count) } release to Library
   *[other] Added { NUMBER($count) } releases to Library
    }
pill-add-playlist = { PLURAL($count) ->
    [one] Added { NUMBER($count) } track to "{ $title }"
   *[other] Added { NUMBER($count) } tracks to "{ $title }"
    }
pill-add-downloads = { PLURAL($count) ->
    [one] Added { NUMBER($count) } track to downloads
   *[other] Added { NUMBER($count) } tracks to downloads
    }
pill-add-album = Added "{ $title }" to Queue
pill-undo-remove-all = Undo remove all
pill-undo = Undo
push-bell-label = Notifications for { $title }
push-bell-remove-label = Remove notifications for { $title }
start-time-today = { $minutes ->
    [omit] Today { $clock }
   *[other] Today { $clock } · in { NUMBER($minutes) } min
    }
start-time-tomorrow = Tomorrow { $clock }
start-time-date = { $date } { $clock }

row-episode-minutes-left = { NUMBER($minutes) } min left
row-episode-hours-left = { NUMBER($hours) } h left
row-episode-hours-minutes-left = { NUMBER($hours) } h { NUMBER($minutes) } min left
row-episode-played = Played

request-no-podcasts = This index has no podcasts.
request-unavailable = musicindex is not available
request-cannot-run-search = musicindex cannot run this search
scope-releases = Releases
scope-tracks = Tracks
scope-artists = Artists
scope-backstage = Backstage
scope-podcasts = Podcasts

kind-album = Album
release-section-albums = Albums and EPs
release-section-singles = Singles

release-filter-all = All
singles-count = { NUMBER($count) } Singles
singles-open-count = { NUMBER($count) }+ Singles
singles-play = Play { NUMBER($count) } Singles
singles-all-count = All { NUMBER($count) } Singles
singles-all = All Singles
singles-span = { $from } to { $to }
singles-group-label = { $artist }: { NUMBER($count) } singles, { $dates }
singles-group-open-label = { $artist }: { NUMBER($count) } or more singles, { $dates }
kind-ep = EP
kind-single = Single
link-label-confirmed = Confirmed
link-label-role-from-release = Role from the release
link-label-claim = Claim
link-label-name = Name
link-help-confirmed = The two feeds name each other and give this role.
link-help-role-from-release = The two feeds name each other. The role comes from the release.
link-help-claim = Only one feed names the other. The link waits for the other feed.
link-help-name = Only a name. No feed is linked.
link-row-role-from-release = role from the release
link-row-claim = claim
link-row-name = name
role-artist = Artist
role-label = Label
role-hosting = Publisher
role-curator = Curator
role-producer = Producer
role-host = Host
role-author = Author
role-network = Network
role-sponsor = Sponsor
row-feed = Feed
count-playlist = { PLURAL($count) ->
    [one] { NUMBER($count) } playlist
   *[other] { NUMBER($count) } playlists
    }
row-unknown-artist = Unknown artist
row-playlist = Playlist
row-unknown-song = Unknown song
row-track-not-indexed = Track not indexed
row-track = Track
row-artist-name = Artist name
row-show = Show
row-episode = Episode
row-release = Release
private-feed-error-unreadable = This address does not give a feed that Rainbrook can read. Make sure that you copied the feed URL, not the web page.
private-feed-error-no-medium = This feed does not say what kind of feed it is. Ask its publisher to add a podcast:medium tag.
private-feed-error-no-audio-enclosure = This feed has no audio to play.
private-feed-error-network = Rainbrook cannot reach this address. Check the network connection and try again.
private-feed-error-status = The server did not give this feed. Make sure that the feed URL is correct, or try again later.
private-feed-mark = Private
private-feed-alert = Rainbrook cannot add this feed
private-feed-untitled = Untitled feed
library-new-heading-today = Today
library-new-heading-this-week = This Week
library-new-heading-earlier = Earlier
library-new-track-in = New track in { $release }
library-new-playlist-from = New playlist from { $curator }
library-new-accessibility = { $title }, { $subtitle }, New
library-new-track-count = { PLURAL($count) ->
    [one] { NUMBER($count) } new track
   *[other] { NUMBER($count) } new tracks
    }
library-new-item-count = { PLURAL($count) ->
    [one] { NUMBER($count) } new item
   *[other] { NUMBER($count) } new items
    }
library-playlist-section-yours = Your playlists
library-playlist-section-curators = Curators you follow
library-playlist-section-public-list = Public playlists

search-field-artist-values = an artist name
search-field-artist-description = The track artist or the album artist
search-field-artist-placeholder = artist name
search-field-title-values = a title
search-field-title-description = The track title or the release title
search-field-title-placeholder = track title
search-field-release-values = a release title
search-field-release-description = The release title
search-field-release-placeholder = release title
search-field-kind-description = The release kind. Use commas for more than one kind
search-field-in-description = Search only the Library or only the Index
search-field-date-values = a date or a month
search-field-after-description = Released on this date or after it
search-field-before-description = Released on this date or before it
search-field-duration-description = The track duration
search-field-host-values = a host name
search-field-host-description = The host of the feed URL
search-field-host-placeholder = host name
search-field-role-description = The role of a publisher feed
search-field-is-description = The Library state of the track
search-field-playlist-values = a playlist name
search-field-playlist-description = The tracks of a playlist
search-field-playlist-placeholder = playlist name
search-field-has-description = A value split or an image of its own
search-value-album = A release with many tracks
search-value-ep = A short release
search-value-single = A release with one track
search-value-playlist = A playlist feed
search-value-artist = An artist feed
search-value-label = A label feed
search-value-curator = A curator feed
search-value-library = Only the Library
search-value-index = Only Music Index
search-value-downloaded = Each track is downloaded
search-value-partial = Some tracks are downloaded
search-value-ready = Ready for a show
search-value-removed = Removed from its feed
search-value-split = A value block with payment routes
search-value-image = An image of its own
search-error-unknown-value = { $field } cannot read { $value }. Use one of these values: { $values }
search-error-one-value-only = { $field } takes one value, for example { $example }
search-error-not-a-date = { $field } needs a date, for example { $example }
search-error-not-a-duration = duration: needs a comparison or a range, for example { $example }
search-error-excluded-scope = in: cannot have a -. Use in:library or in:index
search-error-not-a-host = host: needs a host name with no scheme, path, port or user
search-error-one-host-only = host: takes one host only. Use -host: to exclude a host
search-error-one-role-only = role: takes one role only. Use -role: to exclude a role
search-needs-word-title = Music Index needs a word or a field to search for
search-needs-word-text = Add a word, a phrase or a field.
search-library-only-title = This search uses a Library field
search-library-only-text = Remove is:, playlist:, has: or in:library to search Music Index.
search-no-results-title = No results
search-conflict-text = The search asks for the Library and for Music Index only. Remove one of the fields.
search-role-unavailable-title = Music Index cannot search role: yet
search-role-unavailable-text = Remove the field to search Music Index.
search-no-index-rows-text = Music Index has no rows for these fields.
search-cannot-run = This search cannot run
search-unsupported-text = Remove the - from the field.
search-exclusion-limit-text = Remove a - term to search Music Index.
search-exclusion-limit-title = Music Index takes up to { NUMBER($count) } exclusions
search-scope-publisher-title = { PLURAL($count) ->
    [one] { $tokens } does not apply to artists and labels
   *[other] { $tokens } do not apply to artists and labels
    }
search-scope-publisher-text = { PLURAL($count) ->
    [one] Remove the field to search artists and labels.
   *[other] Remove the fields to search artists and labels.
    }
search-scope-feed-title = { PLURAL($count) ->
    [one] { $tokens } does not apply to releases
   *[other] { $tokens } do not apply to releases
    }
search-scope-feed-text = { PLURAL($count) ->
    [one] Remove the field to search releases.
   *[other] Remove the fields to search releases.
    }
search-scope-track-title = { PLURAL($count) ->
    [one] { $tokens } does not apply to tracks
   *[other] { $tokens } do not apply to tracks
    }
search-scope-track-text = { PLURAL($count) ->
    [one] Remove the field to search tracks.
   *[other] Remove the fields to search tracks.
    }
search-scope-podcast-title = { PLURAL($count) ->
    [one] { $tokens } does not apply to podcasts
   *[other] { $tokens } do not apply to podcasts
    }
search-scope-podcast-text = { PLURAL($count) ->
    [one] Remove the field to search podcasts.
   *[other] Remove the fields to search podcasts.
    }
search-unsupported-empty = Music Index cannot apply this search yet
search-unsupported-title = Music Index cannot exclude { $tokens } yet
search-token-list = { $first } and { $last }
search-saved-positive-word = The saved filter cannot use "{ $text }". Put - before it to hide it.
search-saved-library-field = The saved filter cannot use { $token }
search-saved-playlist = The saved filter cannot use kind:playlist
search-saved-unsupported-exclusion = The saved filter cannot exclude { $token }
search-saved-no-common-kind = The kind: terms have no common kind
search-saved-no-catalog-kind = The kind: terms give no catalog filter
search-saved-not-full-host = Use a full host name for { $value }, for example wavlake.com
search-saved-partial = This list does not apply { $tokens } of the saved filter

## Credit role and group names (musicindex ADR 0162 R-LANG-10).

credit-group-music = Music
credit-role-band = Band
credit-role-vocalist = Vocalist
credit-role-guitarist = Guitarist
credit-role-bassist = Bassist
credit-role-drummer = Drummer
credit-role-keyboardist = Keyboardist
credit-role-musician = Musician
credit-group-creative-direction = Creative Direction
credit-role-director = Director
credit-role-assistant-director = Assistant Director
credit-role-executive-producer = Executive Producer
credit-role-senior-producer = Senior Producer
credit-role-producer = Producer
credit-role-associate-producer = Associate Producer
credit-role-development-producer = Development Producer
credit-role-creative-director = Creative Director
credit-group-cast = Cast
credit-role-host = Host
credit-role-co-host = Co-Host
credit-role-guest-host = Guest Host
credit-role-guest = Guest
credit-role-voice-actor = Voice Actor
credit-role-narrator = Narrator
credit-role-announcer = Announcer
credit-role-reporter = Reporter
credit-group-writing = Writing
credit-role-author = Author
credit-role-editorial-director = Editorial Director
credit-role-co-writer = Co-Writer
credit-role-writer = Writer
credit-role-songwriter = Songwriter
credit-role-guest-writer = Guest Writer
credit-role-story-editor = Story Editor
credit-role-managing-editor = Managing Editor
credit-role-script-editor = Script Editor
credit-role-script-coordinator = Script Coordinator
credit-role-researcher = Researcher
credit-role-editor-writing = Editor
credit-role-fact-checker = Fact Checker
credit-role-translator = Translator
credit-role-transcriber = Transcriber
credit-role-logger = Logger
credit-group-audio-production = Audio Production
credit-role-studio-coordinator = Studio Coordinator
credit-role-technical-director = Technical Director
credit-role-technical-manager = Technical Manager
credit-role-audio-engineer = Audio Engineer
credit-role-remote-recording-engineer = Remote Recording Engineer
credit-role-post-production-engineer = Post Production Engineer
credit-group-audio-post-production = Audio Post-Production
credit-role-audio-editor = Audio Editor
credit-role-sound-designer = Sound Designer
credit-role-foley-artist = Foley Artist
credit-role-composer = Composer
credit-role-theme-music = Theme Music
credit-role-music-production = Music Production
credit-role-music-contributor = Music Contributor
credit-group-administration = Administration
credit-role-production-coordinator = Production Coordinator
credit-role-booking-coordinator = Booking Coordinator
credit-role-production-assistant = Production Assistant
credit-role-content-manager = Content Manager
credit-role-marketing-manager = Marketing Manager
credit-role-sales-representative = Sales Representative
credit-role-sales-manager = Sales Manager
credit-group-visuals = Visuals
credit-role-graphic-designer = Graphic Designer
credit-role-cover-art-designer = Cover Art Designer
credit-group-community = Community
credit-role-social-media-manager = Social Media Manager
credit-group-misc = Misc.
credit-role-consultant = Consultant
credit-role-intern = Intern
credit-group-video-production = Video Production
credit-role-camera-operator = Camera Operator
credit-role-lighting-designer = Lighting Designer
credit-role-camera-grip = Camera Grip
credit-role-assistant-camera = Assistant Camera
credit-group-video-post-production = Video Post-Production
credit-role-editor-video = Editor
credit-role-assistant-editor = Assistant Editor

## Show Payment Options in the musicindex glossary
song-option-in-use = Your settings now
song-option-values = { EXACT($count) ->
    [0] Song part { $percent } %, no fee
    [1] Song part { $percent } %, { $first } is a fee
    [2] Song part { $percent } %, { $first } and { $second } are fees
   *[other] Song part { $percent } %, { NUMBER($count) } recipients are fees
    }
song-option-other = Other values
song-apps-episode-fees-first = Fees first
song-apps-episode-song-part-first = Song part first
song-apps-episode-no-song-payments = No song payments
song-apps-live-fees-first = Apps that follow the live song
song-apps-live-no-song-payments = Apps that do not follow the live song
song-fact-source-test = Tested on { $date }
song-fact-source-code = From the code of { $date }
song-fact-source-operator = Not tested, reported on { $date }
song-fact-cut-kept = The app keeps { $percent } of the boost.
song-fact-cut-added = The app adds { $percent } for itself on top of the boost.
song-fact-note-no-own-value-block = In the test, the live show had no payments of its own.
song-fact-note-auto-boost-pays-show = An auto-boost pays the show recipients.
song-fact-note-private-episode-pays-show = A private episode pays the show recipients.

## Row And Batch Payment Controls in the musicindex glossary
song-result-show-gets = Show gets
song-result-show = The show
song-result-song = The song
song-result-own-values = Own values
song-result-while-song = While this song plays
song-result-while-selected-songs = While each selected song plays
song-result-pays-show = Pays the show recipients
song-result-pays = { EXACT($count) ->
    [1] Pays { $first }
    [2] Pays { $first } and { $second }
    [3] Pays { $first }, { $second } and { $third }
   *[other] Pays { $first }, { $second } and { NUMBER($more) } more
    }
own-recipients-apps-playback-time = Apps that pay these recipients
own-recipients-apps-listener-selects = Apps that pay these recipients when the listener selects them
own-recipients-apps-show-recipients = Apps that pay the show recipients
