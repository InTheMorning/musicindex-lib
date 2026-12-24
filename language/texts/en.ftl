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
