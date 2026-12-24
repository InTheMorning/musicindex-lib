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
