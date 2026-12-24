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
player-drop-limit = The network did not come back within { NUMBER($minutes) } minutes. Tap Play to continue.
player-stall-budget = The stream did not respond within { NUMBER($seconds) } seconds. Check your connection, then tap Play.
player-behind-live = { $duration } behind live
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
action-remove-from-playlist = Remove from Playlist
action-remove-from-up-next = Remove
action-mark-heard = Mark as Heard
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
page-download-all = Download All
page-remove-all-downloads = Remove All Downloads
page-following = Following
page-follow = Follow
page-playlist-order = Reverse, now Playlist Order
page-playlist-order-reversed = Reverse, now Playlist Order, Reversed
page-track-order = Reverse, now Track Order
page-track-order-reversed = Reverse, now Track Order, Reversed
page-reverse = Reverse
page-artist-releases = Artist · { PLURAL($count) ->
    [one] { NUMBER($count) } release
   *[other] { NUMBER($count) } releases
    }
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
    [one] Added to Up Next
   *[other] Added { NUMBER($count) } tracks to Up Next
    }
pill-undo-remove-all = Undo remove all
pill-undo = Undo

request-no-podcasts = This index has no podcasts.
request-unavailable = musicindex is not available
request-cannot-run-search = musicindex cannot run this search
scope-releases = Releases
scope-tracks = Tracks
scope-artists = Artists
scope-backstage = Backstage
scope-podcasts = Podcasts

kind-album = Album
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
row-track-not-indexed = Track not indexed
row-track = Track
row-artist-name = Artist name
row-show = Show
row-episode = Episode
library-unverified-link = unverified link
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
