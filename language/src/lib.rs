//! Shared client messages and number text (musicindex ADR 0162).

pub mod credit_roles;
pub mod date;
pub mod number;
pub mod song_option;

pub use number::Rounding;

use fixed_decimal::Decimal;
use fluent_bundle::{
    FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle, types::FluentNumber,
};
use icu_locale_core::{Locale, locale, subtags::region};
use std::sync::LazyLock;
use unic_langid::LanguageIdentifier;

type Bundle = FluentBundle<FluentResource>;

const FR_SOURCE: &str = include_str!("../texts/fr.ftl");

static EN: LazyLock<Bundle> =
    LazyLock::new(|| bundle(Language::En, include_str!("../texts/en.ftl"), None));
static FR: LazyLock<Bundle> = LazyLock::new(|| bundle(Language::Fr, FR_SOURCE, None));
static FR_CA: LazyLock<Bundle> = LazyLock::new(|| {
    bundle(
        Language::FrCa,
        FR_SOURCE,
        Some(include_str!("../texts/fr-CA.ftl")),
    )
});

/// The language of a client message
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English.
    En,
    /// French.
    Fr,
    /// Quebec French.
    FrCa,
}

impl Language {
    /// Gets the language from a BCP 47 tag
    ///
    /// The function also accepts Android tags with underscores.
    /// It gives English if the tag is invalid or its language is not French.
    #[must_use]
    pub fn from_tag(tag: &str) -> Self {
        match tag.replace('_', "-").parse::<Locale>() {
            Ok(locale)
                if locale.id.language.as_str() == "fr"
                    && locale.id.region == Some(region!("CA")) =>
            {
                Self::FrCa
            }
            Ok(locale) if locale.id.language.as_str() == "fr" => Self::Fr,
            _ => Self::En,
        }
    }

    /// Gives the language tag
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::FrCa => "fr-CA",
        }
    }

    fn locale(self) -> Locale {
        match self {
            Self::En => locale!("en"),
            Self::Fr => locale!("fr"),
            Self::FrCa => locale!("fr-CA"),
        }
    }

    /// Formats a message with named values in this language
    ///
    /// If the selected language has no message, English supplies the text and number format.
    ///
    /// # Examples
    /// ```
    /// use musicindex_language::{Language, Message, Value};
    /// assert_eq!(
    ///     Language::En.text(Message::CountSat, &[("count", Value::Count(5000))]),
    ///     "5,000 sats"
    /// );
    /// ```
    #[must_use]
    pub fn text(self, message: Message, values: &[(&'static str, Value<'_>)]) -> String {
        let selected = match self {
            Self::En => &*EN,
            Self::Fr => &*FR,
            Self::FrCa => &*FR_CA,
        };
        text(selected, &EN, message, values)
    }

    /// Gives the number function for the bundle of a client
    ///
    /// The client gives it to `FluentBundle::set_formatter`. A number then has the group and
    /// decimal signs of this language. The fraction digits of the number apply, and a number
    /// without a maximum has a maximum of three. Fluent keeps a number as an `f64`, so a count
    /// above 2^53 can lose digits.
    ///
    /// # Examples
    /// ```
    /// use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
    /// use musicindex_language::Language;
    /// let mut bundle = FluentBundle::new(vec!["fr".parse()?]);
    /// bundle.set_use_isolating(false);
    /// bundle.set_formatter(Some(Language::Fr.number_formatter()));
    /// let source = "pistes = { $count } pistes".to_owned();
    /// bundle.add_resource(FluentResource::try_new(source).unwrap()).unwrap();
    /// let args = FluentArgs::from_iter([("count", 5000)]);
    /// let pattern = bundle.get_message("pistes").and_then(|m| m.value()).unwrap();
    /// let text = bundle.format_pattern(pattern, Some(&args), &mut vec![]);
    /// assert_eq!(text, "5\u{202f}000 pistes");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn number_formatter<M>(self) -> fn(&FluentValue<'_>, &M) -> Option<String> {
        match self {
            Self::En => |value, _| fluent_number(value, Self::En),
            Self::Fr => |value, _| fluent_number(value, Self::Fr),
            Self::FrCa => |value, _| fluent_number(value, Self::FrCa),
        }
    }
}

fn fluent_number(value: &FluentValue<'_>, language: Language) -> Option<String> {
    let FluentValue::Number(number) = value else {
        return None;
    };
    let minimum = number.options.minimum_fraction_digits.unwrap_or(0);
    let maximum = number.options.maximum_fraction_digits.unwrap_or(3);
    Some(number::decimal(
        number.value,
        minimum,
        maximum.max(minimum),
        Rounding::HalfEven,
        language,
    ))
}

macro_rules! messages {
    ($($(#[$attribute:meta])* $variant:ident => $key:literal),+ $(,)?) => {
        /// A key in the shared client messages
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Message {
            $($(#[$attribute])* $variant),+
        }

        impl Message {
            /// All keys in the English file.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// Gives the Fluent key
            #[must_use]
            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key),+
                }
            }

            /// Gives the message of a Fluent key
            #[must_use]
            pub fn from_key(key: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|message| message.key() == key)
            }
        }
    };
}

messages! {
    CountSat => "count-sat",
    CountTrack => "count-track",
    CountRelease => "count-release",
    CountArtist => "count-artist",
    Sentences => "sentences",
    DateShort => "date-short",
    BoostFailed => "boost-failed",
    BoostNoPayment => "boost-no-payment",
    BoostPaid => "boost-paid",
    BoostPaymentsFailed => "boost-payments-failed",
    BoostPaymentsUnknown => "boost-payments-unknown",
    BoostRetry => "boost-retry",
    BoostNoBoost => "boost-no-boost",
    BoostConnectWallet => "boost-connect-wallet",
    BoostLimit => "boost-limit",
    BoostNoRecipient => "boost-no-recipient",
    BoostTooShort => "boost-too-short",
    BoostNeverRelease => "boost-never-release",
    BoostNeverStation => "boost-never-station",
    BoostSongPaidToday => "boost-song-paid-today",
    BoostHeartOff => "boost-heart-off",
    BoostHeartOffRelease => "boost-heart-off-release",
    BoostHeartOffStation => "boost-heart-off-station",
    BoostHeartNoRecipient => "boost-heart-no-recipient",
    BoostHeartBefore => "boost-heart-before",
    BoostHeartBeforeWithTime => "boost-heart-before-with-time",
    BoostHeartAccessibility => "boost-heart-accessibility",
    BoostHeartAccessibilityWithTime => "boost-heart-accessibility-with-time",
    BoostHeartAfter => "boost-heart-after",
    BoostHeartAfterWithRecipients => "boost-heart-after-with-recipients",
    BoostHistoryFailed => "boost-history-failed",
    BoostHistoryUnknown => "boost-history-unknown",
    BoostHistoryConfirmed => "boost-history-confirmed",
    BoostHistoryResultLine => "boost-history-result-line",
    BoostHistoryPartConfirmed => "boost-history-part-confirmed",
    BoostHistoryPartFailed => "boost-history-part-failed",
    BoostHistoryPartUnknown => "boost-history-part-unknown",
    BoostHistoryPathKeysend => "boost-history-path-keysend",
    BoostHistoryPathAddress => "boost-history-path-address",
    BoostHistoryPathAddressKeysend => "boost-history-path-address-keysend",
    BoostHistoryPathAddressInvoice => "boost-history-path-address-invoice",
    BoostHistoryWalletError => "boost-history-wallet-error",
    BoostHistoryWalletBalance => "boost-history-wallet-balance",
    BoostHistoryWalletBudget => "boost-history-wallet-budget",
    BoostHistoryUnsupported => "boost-history-unsupported",
    BoostHistoryInvalidResponse => "boost-history-invalid-response",
    BoostHistoryNotSent => "boost-history-not-sent",
    BoostHistoryAddressFailed => "boost-history-address-failed",
    BoostRouteNode => "boost-route-node",
    BoostRouteAddress => "boost-route-address",
    BoostRouteShares => "boost-route-shares",
    BoostRouteFeeText => "boost-route-fee-text",
    BoostRouteRecipients => "boost-route-recipients",
    BoostRouteNoRecipients => "boost-route-no-recipients",
    BoostRouteFees => "boost-route-fees",
    BoostRouteNoFees => "boost-route-no-fees",
    BoostRouteOther => "boost-route-other",
    BoostRouteName => "boost-route-name",
    BoostRouteFeeName => "boost-route-fee-name",
    BoostRouteMore => "boost-route-more",
    BoostEditAmount => "boost-edit-amount",
    BoostEditTime => "boost-edit-time",
    BoostEditLimit => "boost-edit-limit",
    BoostEditLength => "boost-edit-length",
    BoostSendButton => "boost-send-button",
    BoostUnknownEpisodeSong => "boost-unknown-episode-song",
    BoostUnpaidOwnRecipients => "boost-unpaid-own-recipients",
    BoostNothingToPay => "boost-nothing-to-pay",
    BoostUnpaidPart => "boost-unpaid-part",
    BoostRoutingFeeEstimate => "boost-routing-fee-estimate",
    BoostPaymentsFooter => "boost-payments-footer",
    BoostSettingsOn => "boost-settings-on",
    BoostSettingsOff => "boost-settings-off",
    BoostOverrideRelease => "boost-override-release",
    BoostOverrideStation => "boost-override-station",
    BoostOverrideNever => "boost-override-never",
    BoostOverrideDefault => "boost-override-default",
    BoostAutoBoostFooter => "boost-auto-boost-footer",
    BoostHistoryFooter => "boost-history-footer",
    BoostAmountRange => "boost-amount-range",
    WalletNotConnection => "wallet-not-connection",
    WalletStorageFailure => "wallet-storage-failure",
    WalletRelayConnection => "wallet-relay-connection",
    WalletConnectedAlias => "wallet-connected-alias",
    WalletConnected => "wallet-connected",
    WalletNeedsKeysend => "wallet-needs-keysend",
    WalletNoInfo => "wallet-no-info",
    WalletUnsupportedEncryption => "wallet-unsupported-encryption",
    WalletRelayRejected => "wallet-relay-rejected",
    WalletInvalidResponse => "wallet-invalid-response",
    WalletInvalidScheme => "wallet-invalid-scheme",
    WalletInvalidKey => "wallet-invalid-key",
    WalletInvalidRelay => "wallet-invalid-relay",
    WalletInvalidSecret => "wallet-invalid-secret",
    WalletUnsupportedPayment => "wallet-unsupported-payment",
    WalletError => "wallet-error",
    WalletTimeout => "wallet-timeout",
    QueueEndStop => "queue-end-stop",
    QueueEndPlayStation => "queue-end-play-station",
    QueueEndRepeatContext => "queue-end-repeat-context",
    QueueSelectedCount => "queue-selected-count",
    PlayerSourceFormats => "player-source-formats",
    PlayerSourceStream => "player-source-stream",
    PlayerSourceAlternateStream => "player-source-alternate-stream",
    PlayerSourceVersions => "player-source-versions",
    PlayerSourceQuality => "player-source-quality",
    PlayerSourceUsualQuality => "player-source-usual-quality",
    PlayerSourceAudio => "player-source-audio",
    PlayerSourceVideo => "player-source-video",
    PlayerSourceHeight => "player-source-height",
    PlayerSourceBitrate => "player-source-bitrate",
    PlayerDropLimit => "player-drop-limit",
    PlayerStallBudget => "player-stall-budget",
    PlayerCouldNotPlay => "player-could-not-play",
    PlayerStreamEnded => "player-stream-ended",
    PlayerBehindLive => "player-behind-live",
    PlayerSongs => "player-songs",
    PlayerSongNumber => "player-song-number",
    PlayerSpokenSeconds => "player-spoken-seconds",
    PlayerSpokenSecondsBehindLive => "player-spoken-seconds-behind-live",
    PlayerSpokenMinutes => "player-spoken-minutes",
    PlayerSpokenMinutesBehindLive => "player-spoken-minutes-behind-live",
    PlayerSpokenMinutesSeconds => "player-spoken-minutes-seconds",
    PlayerSpokenMinutesSecondsBehindLive => "player-spoken-minutes-seconds-behind-live",
    PlayerSpokenHours => "player-spoken-hours",
    PlayerSpokenHoursBehindLive => "player-spoken-hours-behind-live",
    PlayerSpokenHoursSeconds => "player-spoken-hours-seconds",
    PlayerSpokenHoursSecondsBehindLive => "player-spoken-hours-seconds-behind-live",
    PlayerSpokenHoursMinutes => "player-spoken-hours-minutes",
    PlayerSpokenHoursMinutesBehindLive => "player-spoken-hours-minutes-behind-live",
    PlayerSpokenHoursMinutesSeconds => "player-spoken-hours-minutes-seconds",
    PlayerSpokenHoursMinutesSecondsBehindLive => "player-spoken-hours-minutes-seconds-behind-live",
    PlayerInterrupted => "player-interrupted",
    PlayerCannotPlay => "player-cannot-play",
    PlayerWaitingForNetwork => "player-waiting-for-network",
    PlayerNoStation => "player-no-station",
    PlayerSeekSpoken => "player-seek-spoken",
    StreamDefaultArtist => "stream-default-artist",
    DownloadNotInLibrary => "download-not-in-library",
    DownloadInLibrary => "download-in-library",
    DownloadQueued => "download-queued",
    DownloadQueuedWithReason => "download-queued-with-reason",
    DownloadWaitsForWifi => "download-waits-for-wifi",
    DownloadMusic => "download-music",
    DownloadAutoLabel => "download-auto-label",
    DownloadWifiOnly => "download-wifi-only",
    DownloadAutoMusicHelp => "download-auto-music-help",
    DownloadAutoPodcastsHelp => "download-auto-podcasts-help",
    DownloadAutoOff => "download-auto-off",
    DownloadAutoMusic => "download-auto-music",
    DownloadAutoPodcasts => "download-auto-podcasts",
    DownloadAutoOn => "download-auto-on",
    DownloadDownloaded => "download-downloaded",
    DownloadFailed => "download-failed",
    DownloadPercent => "download-percent",
    DownloadPartly => "download-partly",
    ActionAddToLibrary => "action-add-to-library",
    DownloadPagePartly => "download-page-partly",
    DownloadPageRunning => "download-page-running",
    ActionPlayNext => "action-play-next",
    ActionAddToQueue => "action-add-to-queue",
    ActionAddToPlaylist => "action-add-to-playlist",
    ActionCopyRssUrl => "action-copy-rss-url",
    ActionRemoveFromLibrary => "action-remove-from-library",
    ActionDownload => "action-download",
    ActionRemoveDownload => "action-remove-download",
    ActionRemoveFromPlaylist => "action-remove-from-playlist",
    ActionRemoveFromUpNext => "action-remove-from-up-next",
    ActionMarkHeard => "action-mark-heard",
    ActionReport => "action-report",
    LiveNotReviewed => "live-not-reviewed",
    ActionReportConcern => "action-report-concern",
    ReportSubject => "report-subject",
    ReportTitle => "report-title",
    ReportPodcast => "report-podcast",
    ReportLiveItem => "report-live-item",
    ReportFeedGuid => "report-feed-guid",
    ReportTrackGuid => "report-track-guid",
    ReportAppVersion => "report-app-version",
    ReportReason => "report-reason",
    InformationFeePercentage => "information-fee-percentage",
    InformationFeeNote => "information-fee-note",
    InformationTitle => "information-title",
    InformationLinks => "information-links",
    InformationPayments => "information-payments",
    InformationCredits => "information-credits",
    InformationFromRelease => "information-from-release",
    InformationPublisherNote => "information-publisher-note",
    InformationEmpty => "information-empty",
    InformationNoRecipient => "information-no-recipient",
    InformationTypeNotStated => "information-type-not-stated",
    InformationFromTime => "information-from-time",
    InformationRemoteStart => "information-remote-start",
    InformationEnd => "information-end",
    InformationFeedNotIndexed => "information-feed-not-indexed",
    InformationFromChapters => "information-from-chapters",
    InformationTryAgain => "information-try-again",
    InformationType => "information-type",
    InformationCustomKey => "information-custom-key",
    InformationCustomValue => "information-custom-value",
    InformationCopy => "information-copy",
    InformationValueTimeSplits => "information-value-time-splits",
    InfoListing => "info-listing",
    InfoRss => "info-rss",
    InfoOpenRelease => "info-open-release",
    InfoSupportLinks => "info-support-links",
    InfoCopyStream => "info-copy-stream",
    InfoEditStation => "info-edit-station",
    InfoWebsite => "info-website",
    InfoSong => "info-song",
    InfoNowPlaying => "info-now-playing",
    InfoStation => "info-station",
    StationReadFailed => "station-read-failed",
    StationNext => "station-next",
    StationLiveNow => "station-live-now",
    StationStream => "station-stream",
    StationStreamEmpty => "station-stream-empty",
    StationStreamInvalid => "station-stream-invalid",
    StationStreamCredentials => "station-stream-credentials",
    StationStreamFragment => "station-stream-fragment",
    StationAlternateEmpty => "station-alternate-empty",
    StationAlternateInvalid => "station-alternate-invalid",
    StationAlternateCredentials => "station-alternate-credentials",
    StationAlternateFragment => "station-alternate-fragment",
    StationSameStreams => "station-same-streams",
    StationTrackInfo => "station-track-info",
    StationListFull => "station-list-full",
    PageExplicitHidden => "page-explicit-hidden",
    PageIncompleteTracks => "page-incomplete-tracks",
    PageNoPlayableTracks => "page-no-playable-tracks",
    PlayBlockExplicitSetting => "play-block-explicit-setting",
    PageDownloadAll => "page-download-all",
    PageStopDownloads => "page-stop-downloads",
    PageRemoveAllDownloads => "page-remove-all-downloads",
    PageFollowing => "page-following",
    PageFollow => "page-follow",
    ListSort => "list-sort",
    ListView => "list-view",
    ListRows => "list-rows",
    ListTiles => "list-tiles",
    ListNewest => "list-newest",
    ListOldest => "list-oldest",
    ListAToZ => "list-a-to-z",
    ListZToA => "list-z-to-a",
    ListPageOrder => "list-page-order",
    ListPageOrderReversed => "list-page-order-reversed",
    ListOptions => "list-options",
    ListOptionsNow => "list-options-now",
    ListShow => "list-show",
    ListAllReleases => "list-all-releases",
    ListDownloadedOnly => "list-downloaded-only",
    ListPrivateFeedsOnly => "list-private-feeds-only",
    ListShuffle => "list-shuffle",
    ListClear => "list-clear",
    ListSelect => "list-select",
    ListRelevance => "list-relevance",
    PagePlaylistOrder => "page-playlist-order",
    PagePlaylistOrderReversed => "page-playlist-order-reversed",
    PageTrackOrder => "page-track-order",
    PageTrackOrderReversed => "page-track-order-reversed",
    PageReverse => "page-reverse",
    PageArtist => "page-artist",
    PagePlaylist => "page-playlist",
    PageUpdatedDate => "page-updated-date",
    PageEpisodes => "page-episodes",
    PageTrackMinutes => "page-track-minutes",
    PageTrackHours => "page-track-hours",
    PageTrackHoursMinutes => "page-track-hours-minutes",
    PageEpisodeMinutes => "page-episode-minutes",
    PageEpisodeHours => "page-episode-hours",
    PageEpisodeHoursMinutes => "page-episode-hours-minutes",
    /// The time left in minutes.
    RowEpisodeMinutesLeft => "row-episode-minutes-left",
    /// The time left in hours.
    RowEpisodeHoursLeft => "row-episode-hours-left",
    /// The time left in hours and minutes.
    RowEpisodeHoursMinutesLeft => "row-episode-hours-minutes-left",
    /// The label for a played episode.
    RowEpisodePlayed => "row-episode-played",
    PillRemoveTrack => "pill-remove-track",
    PillRemoveRelease => "pill-remove-release",
    PillRemoveArtist => "pill-remove-artist",
    PillRemoveDownload => "pill-remove-download",
    PillRemovePlaylist => "pill-remove-playlist",
    PillRemoveStation => "pill-remove-station",
    PillHeard => "pill-heard",
    PillUpNextPlay => "pill-up-next-play",
    PillUpNextAdd => "pill-up-next-add",
    PillAddTracks => "pill-add-tracks",
    PillAddReleases => "pill-add-releases",
    PillAddPlaylist => "pill-add-playlist",
    PillAddDownloads => "pill-add-downloads",
    PillAddAlbum => "pill-add-album",
    PillUndoRemoveAll => "pill-undo-remove-all",
    PillUndo => "pill-undo",
    PushBellLabel => "push-bell-label",
    PushBellRemoveLabel => "push-bell-remove-label",
    StartTimeToday => "start-time-today",
    StartTimeTomorrow => "start-time-tomorrow",
    StartTimeDate => "start-time-date",
    RequestNoPodcasts => "request-no-podcasts",
    RequestUnavailable => "request-unavailable",
    RequestCannotRunSearch => "request-cannot-run-search",
    ScopeReleases => "scope-releases",
    ScopeTracks => "scope-tracks",
    ScopeArtists => "scope-artists",
    ScopeBackstage => "scope-backstage",
    ScopePodcasts => "scope-podcasts",
    PrivateFeedErrorUnreadable => "private-feed-error-unreadable",
    PrivateFeedErrorNoMedium => "private-feed-error-no-medium",
    PrivateFeedErrorNoAudioEnclosure => "private-feed-error-no-audio-enclosure",
    PrivateFeedErrorNetwork => "private-feed-error-network",
    PrivateFeedErrorStatus => "private-feed-error-status",
    PrivateFeedMark => "private-feed-mark",
    PrivateFeedAlert => "private-feed-alert",
    PrivateFeedUntitled => "private-feed-untitled",
    LibraryNewHeadingToday => "library-new-heading-today",
    LibraryNewHeadingThisWeek => "library-new-heading-this-week",
    LibraryNewHeadingEarlier => "library-new-heading-earlier",
    LibraryNewTrackIn => "library-new-track-in",
    LibraryNewPlaylistFrom => "library-new-playlist-from",
    LibraryNewAccessibility => "library-new-accessibility",
    LibraryNewTrackCount => "library-new-track-count",
    LibraryNewItemCount => "library-new-item-count",
    LibraryPlaylistSectionYours => "library-playlist-section-yours",
    LibraryPlaylistSectionCurators => "library-playlist-section-curators",
    LibraryPlaylistSectionPublicList => "library-playlist-section-public-list",
    RowRelease => "row-release",
    SearchFieldArtistValues => "search-field-artist-values",
    SearchFieldArtistDescription => "search-field-artist-description",
    SearchFieldArtistPlaceholder => "search-field-artist-placeholder",
    SearchFieldTitleValues => "search-field-title-values",
    SearchFieldTitleDescription => "search-field-title-description",
    SearchFieldTitlePlaceholder => "search-field-title-placeholder",
    SearchFieldReleaseValues => "search-field-release-values",
    SearchFieldReleaseDescription => "search-field-release-description",
    SearchFieldReleasePlaceholder => "search-field-release-placeholder",
    SearchFieldKindDescription => "search-field-kind-description",
    SearchFieldInDescription => "search-field-in-description",
    SearchFieldDateValues => "search-field-date-values",
    SearchFieldAfterDescription => "search-field-after-description",
    SearchFieldBeforeDescription => "search-field-before-description",
    SearchFieldDurationDescription => "search-field-duration-description",
    SearchFieldHostValues => "search-field-host-values",
    SearchFieldHostDescription => "search-field-host-description",
    SearchFieldHostPlaceholder => "search-field-host-placeholder",
    SearchFieldRoleDescription => "search-field-role-description",
    SearchFieldIsDescription => "search-field-is-description",
    SearchFieldPlaylistValues => "search-field-playlist-values",
    SearchFieldPlaylistDescription => "search-field-playlist-description",
    SearchFieldPlaylistPlaceholder => "search-field-playlist-placeholder",
    SearchFieldHasDescription => "search-field-has-description",
    SearchValueAlbum => "search-value-album",
    SearchValueEp => "search-value-ep",
    SearchValueSingle => "search-value-single",
    SearchValuePlaylist => "search-value-playlist",
    SearchValueArtist => "search-value-artist",
    SearchValueLabel => "search-value-label",
    SearchValueCurator => "search-value-curator",
    SearchValueLibrary => "search-value-library",
    SearchValueIndex => "search-value-index",
    SearchValueDownloaded => "search-value-downloaded",
    SearchValuePartial => "search-value-partial",
    SearchValueReady => "search-value-ready",
    SearchValueRemoved => "search-value-removed",
    SearchValueSplit => "search-value-split",
    SearchValueImage => "search-value-image",
    SearchErrorUnknownValue => "search-error-unknown-value",
    SearchErrorOneValueOnly => "search-error-one-value-only",
    SearchErrorNotADate => "search-error-not-a-date",
    SearchErrorNotADuration => "search-error-not-a-duration",
    SearchErrorExcludedScope => "search-error-excluded-scope",
    SearchErrorNotAHost => "search-error-not-a-host",
    SearchErrorOneHostOnly => "search-error-one-host-only",
    SearchErrorOneRoleOnly => "search-error-one-role-only",
    SearchNeedsWordTitle => "search-needs-word-title",
    SearchNeedsWordText => "search-needs-word-text",
    SearchLibraryOnlyTitle => "search-library-only-title",
    SearchLibraryOnlyText => "search-library-only-text",
    SearchNoResultsTitle => "search-no-results-title",
    SearchConflictText => "search-conflict-text",
    SearchRoleUnavailableTitle => "search-role-unavailable-title",
    SearchRoleUnavailableText => "search-role-unavailable-text",
    SearchNoIndexRowsText => "search-no-index-rows-text",
    SearchCannotRun => "search-cannot-run",
    SearchUnsupportedText => "search-unsupported-text",
    SearchExclusionLimitText => "search-exclusion-limit-text",
    SearchExclusionLimitTitle => "search-exclusion-limit-title",
    SearchScopePublisherTitle => "search-scope-publisher-title",
    SearchScopePublisherText => "search-scope-publisher-text",
    SearchScopeFeedTitle => "search-scope-feed-title",
    SearchScopeFeedText => "search-scope-feed-text",
    SearchScopeTrackTitle => "search-scope-track-title",
    SearchScopeTrackText => "search-scope-track-text",
    SearchScopePodcastTitle => "search-scope-podcast-title",
    SearchScopePodcastText => "search-scope-podcast-text",
    SearchUnsupportedEmpty => "search-unsupported-empty",
    SearchUnsupportedTitle => "search-unsupported-title",
    SearchTokenList => "search-token-list",
    SearchSavedPositiveWord => "search-saved-positive-word",
    SearchSavedLibraryField => "search-saved-library-field",
    SearchSavedPlaylist => "search-saved-playlist",
    SearchSavedUnsupportedExclusion => "search-saved-unsupported-exclusion",
    SearchSavedNoCommonKind => "search-saved-no-common-kind",
    SearchSavedNoCatalogKind => "search-saved-no-catalog-kind",
    SearchSavedNotFullHost => "search-saved-not-full-host",
    SearchSavedPartial => "search-saved-partial",
    KindAlbum => "kind-album",
    ReleaseFilterAll => "release-filter-all",
    SinglesCount => "singles-count",
    SinglesOpenCount => "singles-open-count",
    SinglesPlay => "singles-play",
    SinglesAllCount => "singles-all-count",
    SinglesAll => "singles-all",
    SinglesSpan => "singles-span",
    SinglesGroupLabel => "singles-group-label",
    SinglesGroupOpenLabel => "singles-group-open-label",
    ReleaseSectionAlbums => "release-section-albums",
    ReleaseSectionSingles => "release-section-singles",
    KindEp => "kind-ep",
    KindSingle => "kind-single",
    LinkLabelConfirmed => "link-label-confirmed",
    LinkLabelRoleFromRelease => "link-label-role-from-release",
    LinkLabelClaim => "link-label-claim",
    LinkLabelName => "link-label-name",
    LinkHelpConfirmed => "link-help-confirmed",
    LinkHelpRoleFromRelease => "link-help-role-from-release",
    LinkHelpClaim => "link-help-claim",
    LinkHelpName => "link-help-name",
    LinkRowRoleFromRelease => "link-row-role-from-release",
    LinkRowClaim => "link-row-claim",
    LinkRowName => "link-row-name",
    RoleArtist => "role-artist",
    RoleLabel => "role-label",
    RoleHosting => "role-hosting",
    RoleCurator => "role-curator",
    RoleProducer => "role-producer",
    RoleHost => "role-host",
    RoleAuthor => "role-author",
    RoleNetwork => "role-network",
    RoleSponsor => "role-sponsor",
    RowFeed => "row-feed",
    CountPlaylist => "count-playlist",
    RowUnknownArtist => "row-unknown-artist",
    RowPlaylist => "row-playlist",
    RowUnknownSong => "row-unknown-song",
    RowTrackNotIndexed => "row-track-not-indexed",
    RowTrack => "row-track",
    RowArtistName => "row-artist-name",
    RowShow => "row-show",
    RowEpisode => "row-episode",

    // Credit role and group names (musicindex ADR 0162 R-LANG-10).
    CreditGroupMusic => "credit-group-music",
    CreditRoleBand => "credit-role-band",
    CreditRoleVocalist => "credit-role-vocalist",
    CreditRoleGuitarist => "credit-role-guitarist",
    CreditRoleBassist => "credit-role-bassist",
    CreditRoleDrummer => "credit-role-drummer",
    CreditRoleKeyboardist => "credit-role-keyboardist",
    CreditRoleMusician => "credit-role-musician",
    CreditGroupCreativeDirection => "credit-group-creative-direction",
    CreditRoleDirector => "credit-role-director",
    CreditRoleAssistantDirector => "credit-role-assistant-director",
    CreditRoleExecutiveProducer => "credit-role-executive-producer",
    CreditRoleSeniorProducer => "credit-role-senior-producer",
    CreditRoleProducer => "credit-role-producer",
    CreditRoleAssociateProducer => "credit-role-associate-producer",
    CreditRoleDevelopmentProducer => "credit-role-development-producer",
    CreditRoleCreativeDirector => "credit-role-creative-director",
    CreditGroupCast => "credit-group-cast",
    CreditRoleHost => "credit-role-host",
    CreditRoleCoHost => "credit-role-co-host",
    CreditRoleGuestHost => "credit-role-guest-host",
    CreditRoleGuest => "credit-role-guest",
    CreditRoleVoiceActor => "credit-role-voice-actor",
    CreditRoleNarrator => "credit-role-narrator",
    CreditRoleAnnouncer => "credit-role-announcer",
    CreditRoleReporter => "credit-role-reporter",
    CreditGroupWriting => "credit-group-writing",
    CreditRoleAuthor => "credit-role-author",
    CreditRoleEditorialDirector => "credit-role-editorial-director",
    CreditRoleCoWriter => "credit-role-co-writer",
    CreditRoleWriter => "credit-role-writer",
    CreditRoleSongwriter => "credit-role-songwriter",
    CreditRoleGuestWriter => "credit-role-guest-writer",
    CreditRoleStoryEditor => "credit-role-story-editor",
    CreditRoleManagingEditor => "credit-role-managing-editor",
    CreditRoleScriptEditor => "credit-role-script-editor",
    CreditRoleScriptCoordinator => "credit-role-script-coordinator",
    CreditRoleResearcher => "credit-role-researcher",
    CreditRoleEditorWriting => "credit-role-editor-writing",
    CreditRoleFactChecker => "credit-role-fact-checker",
    CreditRoleTranslator => "credit-role-translator",
    CreditRoleTranscriber => "credit-role-transcriber",
    CreditRoleLogger => "credit-role-logger",
    CreditGroupAudioProduction => "credit-group-audio-production",
    CreditRoleStudioCoordinator => "credit-role-studio-coordinator",
    CreditRoleTechnicalDirector => "credit-role-technical-director",
    CreditRoleTechnicalManager => "credit-role-technical-manager",
    CreditRoleAudioEngineer => "credit-role-audio-engineer",
    CreditRoleRemoteRecordingEngineer => "credit-role-remote-recording-engineer",
    CreditRolePostProductionEngineer => "credit-role-post-production-engineer",
    CreditGroupAudioPostProduction => "credit-group-audio-post-production",
    CreditRoleAudioEditor => "credit-role-audio-editor",
    CreditRoleSoundDesigner => "credit-role-sound-designer",
    CreditRoleFoleyArtist => "credit-role-foley-artist",
    CreditRoleComposer => "credit-role-composer",
    CreditRoleThemeMusic => "credit-role-theme-music",
    CreditRoleMusicProduction => "credit-role-music-production",
    CreditRoleMusicContributor => "credit-role-music-contributor",
    CreditGroupAdministration => "credit-group-administration",
    CreditRoleProductionCoordinator => "credit-role-production-coordinator",
    CreditRoleBookingCoordinator => "credit-role-booking-coordinator",
    CreditRoleProductionAssistant => "credit-role-production-assistant",
    CreditRoleContentManager => "credit-role-content-manager",
    CreditRoleMarketingManager => "credit-role-marketing-manager",
    CreditRoleSalesRepresentative => "credit-role-sales-representative",
    CreditRoleSalesManager => "credit-role-sales-manager",
    CreditGroupVisuals => "credit-group-visuals",
    CreditRoleGraphicDesigner => "credit-role-graphic-designer",
    CreditRoleCoverArtDesigner => "credit-role-cover-art-designer",
    CreditGroupCommunity => "credit-group-community",
    CreditRoleSocialMediaManager => "credit-role-social-media-manager",
    CreditGroupMisc => "credit-group-misc",
    CreditRoleConsultant => "credit-role-consultant",
    CreditRoleIntern => "credit-role-intern",
    CreditGroupVideoProduction => "credit-group-video-production",
    CreditRoleCameraOperator => "credit-role-camera-operator",
    CreditRoleLightingDesigner => "credit-role-lighting-designer",
    CreditRoleCameraGrip => "credit-role-camera-grip",
    CreditRoleAssistantCamera => "credit-role-assistant-camera",
    CreditGroupVideoPostProduction => "credit-group-video-post-production",
    CreditRoleEditorVideo => "credit-role-editor-video",
    CreditRoleAssistantEditor => "credit-role-assistant-editor",
    SongOptionInUse => "song-option-in-use",
    SongOptionValues => "song-option-values",
    SongOptionOther => "song-option-other",
    SongResultShowGets => "song-result-show-gets",
    SongResultShow => "song-result-show",
    SongResultSong => "song-result-song",
    SongResultOwnValues => "song-result-own-values",
    SongResultWhileSong => "song-result-while-song",
    SongResultWhileSelectedSongs => "song-result-while-selected-songs",
    SongResultPaysShow => "song-result-pays-show",
    SongResultPays => "song-result-pays",
    OwnRecipientsAppsPlaybackTime => "own-recipients-apps-playback-time",
    OwnRecipientsAppsListenerSelects => "own-recipients-apps-listener-selects",
    OwnRecipientsAppsShowRecipients => "own-recipients-apps-show-recipients",
    SongAppsEpisodeFeesFirst => "song-apps-episode-fees-first",
    SongAppsEpisodeSongPartFirst => "song-apps-episode-song-part-first",
    SongAppsEpisodeNoSongPayments => "song-apps-episode-no-song-payments",
    SongAppsLiveFeesFirst => "song-apps-live-fees-first",
    SongAppsLiveNoSongPayments => "song-apps-live-no-song-payments",
    SongFactSourceTest => "song-fact-source-test",
    SongFactSourceCode => "song-fact-source-code",
    SongFactSourceOperator => "song-fact-source-operator",
    SongFactCutKept => "song-fact-cut-kept",
    SongFactCutAdded => "song-fact-cut-added",
    SongFactNoteNoOwnValueBlock => "song-fact-note-no-own-value-block",
    SongFactNoteAutoBoostPaysShow => "song-fact-note-auto-boost-pays-show",
    SongFactNotePrivateEpisodePaysShow => "song-fact-note-private-episode-pays-show",
}

/// A named value in a client message
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value<'a> {
    /// Text from the client.
    Text(&'a str),
    /// An exact integer count.
    Count(i64),
    /// An integer count with more than 64 bits.
    WideCount(i128),
    /// A number with limits on its fraction digits.
    Decimal {
        value: f64,
        minimum: usize,
        maximum: usize,
        rounding: Rounding,
    },
}

fn bundle(language: Language, source: &str, overrides: Option<&str>) -> Bundle {
    let id: LanguageIdentifier = language.tag().parse().unwrap_or_default();
    let mut bundle = Bundle::new_concurrent(vec![id]);
    bundle.set_use_isolating(false);
    if let Ok(resource) = FluentResource::try_new(source.to_owned()) {
        let _ = bundle.add_resource(resource);
    }
    if let Some(resource) =
        overrides.and_then(|source| FluentResource::try_new(source.to_owned()).ok())
    {
        bundle.add_resource_overriding(resource);
    }
    // Numeric values carry their decimal digits through Fluent as text.
    let _ = bundle.add_function("NUMBER", move |args, _| match args {
        [FluentValue::String(value)] => Decimal::try_from_str(value).map_or_else(
            |_| FluentValue::from(value.to_string()),
            |value| number::format(&value, language).into(),
        ),
        _ => FluentValue::Error,
    });
    let _ = bundle.add_function("EXACT", |args, _| match args {
        [FluentValue::String(value)] => value
            .parse::<FluentNumber>()
            .map_or(FluentValue::Error, FluentValue::Number),
        _ => FluentValue::Error,
    });
    let _ = bundle.add_function("PLURAL", move |args, _| {
        let category = match args {
            [FluentValue::String(value)] => Decimal::try_from_str(value)
                .map_or("other", |value| number::plural(&value, language)),
            _ => "other",
        };
        category.into()
    });
    bundle
}

fn text(
    bundle: &Bundle,
    english: &Bundle,
    message: Message,
    values: &[(&'static str, Value<'_>)],
) -> String {
    let mut args = FluentArgs::with_capacity(values.len());
    for (name, value) in values {
        let value = match value {
            Value::Text(value) => FluentValue::from(*value),
            Value::Count(value) => value.to_string().into(),
            Value::WideCount(value) => value.to_string().into(),
            Value::Decimal {
                value,
                minimum,
                maximum,
                rounding,
            } => number::rounded(*value, *minimum, *maximum, *rounding).map_or_else(
                || number::special(*value).into(),
                |value| value.to_string().into(),
            ),
        };
        args.set(*name, value);
    }
    render(bundle, message, &args)
        .or_else(|| render(english, message, &args))
        .unwrap_or_default()
}

fn render(bundle: &Bundle, message: Message, args: &FluentArgs<'_>) -> Option<String> {
    let pattern = bundle.get_message(message.key())?.value()?;
    let mut errors = Vec::new();
    let result = bundle.format_pattern(pattern, Some(args), &mut errors);
    (errors.is_empty() && !result.is_empty()).then(|| result.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_forms_and_english_fallback() {
        let french = bundle(
            Language::Fr,
            r"
count-sat = { PLURAL($count) ->
    [one] { NUMBER($count) } sat
   *[other] { NUMBER($count) } sats
    }
",
            None,
        );
        for (value, expected) in [(0, "0 sat"), (1, "1 sat"), (2, "2 sats")] {
            assert_eq!(
                text(
                    &french,
                    &EN,
                    Message::CountSat,
                    &[("count", Value::Count(value))]
                ),
                expected
            );
        }
        for (value, expected) in [
            (1.5, "1,5 sat"),
            (1_234_567.5, "1\u{202f}234\u{202f}567,5 sats"),
        ] {
            let value = Value::Decimal {
                value,
                minimum: 0,
                maximum: 1,
                rounding: Rounding::HalfEven,
            };
            let args = [("count", value)];
            assert_eq!(text(&french, &EN, Message::CountSat, &args), expected);
        }
        assert_eq!(
            text(
                &french,
                &EN,
                Message::CountTrack,
                &[("count", Value::Count(5000))]
            ),
            "5,000 tracks"
        );
    }

    #[test]
    fn quebec_french_uses_the_variant_then_french_then_english() {
        let english = bundle(
            Language::En,
            "count-artist = { NUMBER($count) } artists",
            None,
        );
        let quebec = bundle(
            Language::FrCa,
            r"
count-track = { NUMBER($count) } pistes
count-release = { PLURAL($count) ->
    [one] { NUMBER($count) } parution
   *[other] { NUMBER($count) } parutions
    }
",
            Some("count-track = { NUMBER($count) } morceaux"),
        );
        let value = Value::Decimal {
            value: 1_234_567.5,
            minimum: 0,
            maximum: 1,
            rounding: Rounding::HalfEven,
        };
        for (message, expected) in [
            (Message::CountTrack, "1\u{a0}234\u{a0}567,5 morceaux"),
            (Message::CountRelease, "1\u{a0}234\u{a0}567,5 parutions"),
            (Message::CountArtist, "1,234,567.5 artists"),
        ] {
            assert_eq!(
                text(&quebec, &english, message, &[("count", value)]),
                expected
            );
        }
        assert_eq!(
            text(
                &quebec,
                &english,
                Message::CountRelease,
                &[("count", Value::Count(0))],
            ),
            "0 parution"
        );
    }

    #[test]
    fn number_formatter_obeys_the_fraction_digits() {
        use fluent_bundle::types::{FluentNumber, FluentNumberOptions};
        let number = |value, minimum, maximum| {
            FluentValue::Number(FluentNumber::new(
                value,
                FluentNumberOptions {
                    minimum_fraction_digits: minimum,
                    maximum_fraction_digits: maximum,
                    ..FluentNumberOptions::default()
                },
            ))
        };
        let english = Language::En.number_formatter::<()>();
        let french = Language::Fr.number_formatter::<()>();
        for (value, en, fr) in [
            (number(0.0, None, None), "0", "0"),
            (number(5000.0, Some(0), None), "5,000", "5\u{202f}000"),
            (number(1.5, Some(2), None), "1.50", "1,50"),
            (number(1.25, None, Some(1)), "1.2", "1,2"),
            (number(1.0, Some(4), None), "1.0000", "1,0000"),
        ] {
            assert_eq!(english(&value, &()).as_deref(), Some(en));
            assert_eq!(french(&value, &()).as_deref(), Some(fr));
        }
        assert_eq!(french(&"5000".into(), &()), None);
    }

    #[test]
    fn french_number_signs_follow_the_locale() {
        let number = FluentValue::from(1_234_567.5);
        for (language, expected) in [
            (Language::Fr, "1\u{202f}234\u{202f}567,5"),
            (Language::FrCa, "1\u{a0}234\u{a0}567,5"),
        ] {
            let formatter = language.number_formatter::<()>();
            assert_eq!(formatter(&number, &()).as_deref(), Some(expected));
        }
    }

    #[test]
    fn tags_select_the_french_region() {
        for tag in [
            "fr-CA",
            "fr_CA",
            "fr-Latn-CA",
            "FR-latn-ca",
            "fr-CA-u-nu-latn",
        ] {
            assert_eq!(Language::from_tag(tag), Language::FrCa, "{tag}");
        }
        for tag in ["fr", "fr-FR", "fr-BE"] {
            assert_eq!(Language::from_tag(tag), Language::Fr, "{tag}");
        }
        for tag in ["en-Latn-CA", "de-DE", "fr!", "fr--CA", "fr-CA-u", ""] {
            assert_eq!(Language::from_tag(tag), Language::En, "{tag}");
        }
    }

    #[test]
    fn languages_have_tags() {
        assert_eq!(Language::Fr.tag(), "fr");
        assert_eq!(Language::FrCa.tag(), "fr-CA");
        assert_eq!(
            Language::from_tag("de").text(Message::CountSat, &[("count", Value::Count(1))]),
            "1 sat"
        );
    }

    #[test]
    fn each_french_message_formats_without_the_english_fallback() {
        let names = include_str!("../texts/en.ftl")
            .split('$')
            .skip(1)
            .filter_map(|text| text.split(|c: char| !c.is_ascii_alphanumeric()).next());
        for count in ["0", "1", "2", "1000000"] {
            let args = FluentArgs::from_iter(names.clone().map(|name| (name, count)));
            for message in Message::ALL {
                for (language, bundle) in [(Language::Fr, &FR), (Language::FrCa, &FR_CA)] {
                    assert!(
                        render(bundle, *message, &args).is_some(),
                        "ADR 0162 R-LANG-2: `{}` cannot format `{}` for {count}. \
                         Correct language/texts/{}.ftl.",
                        language.tag(),
                        message.key(),
                        language.tag()
                    );
                }
            }
        }
    }

    #[test]
    fn quebec_french_replaces_only_its_own_words() {
        for (message, french, quebec) in [
            (Message::RowPlaylist, "Playlist", "Liste de lecture"),
            (Message::ScopePodcasts, "Podcasts", "Balados"),
            (Message::ScopeTracks, "Pistes", "Pistes"),
        ] {
            assert_eq!(Language::Fr.text(message, &[]), french);
            assert_eq!(Language::FrCa.text(message, &[]), quebec);
        }
    }

    #[test]
    fn exact_counts_and_decimal_limits() {
        let args = [("count", Value::Count(9_007_199_254_740_993))];
        assert_eq!(
            Language::En.text(Message::CountSat, &args),
            "9,007,199,254,740,993 sats"
        );
        let args = [("count", Value::Count(i64::MIN))];
        assert_eq!(
            Language::Fr.text(Message::CountSat, &args),
            "-9\u{202f}223\u{202f}372\u{202f}036\u{202f}854\u{202f}775\u{202f}808 sats"
        );
        for (value, expected) in [
            (f64::NAN, "NaN sats"),
            (f64::INFINITY, "∞ sats"),
            (f64::NEG_INFINITY, "-∞ sats"),
        ] {
            let value = Value::Decimal {
                value,
                minimum: 0,
                maximum: usize::MAX,
                rounding: Rounding::HalfEven,
            };
            assert_eq!(
                Language::En.text(Message::CountSat, &[("count", value)]),
                expected
            );
        }
        let value = Value::Decimal {
            value: 1.0,
            minimum: 0,
            maximum: 0,
            rounding: Rounding::HalfEven,
        };
        assert_eq!(
            Language::En.text(Message::CountSat, &[("count", value)]),
            "1 sat"
        );
        assert_eq!(
            number::decimal(2.675, 2, 2, Rounding::HalfEven, Language::En),
            "2.68"
        );
        assert_eq!(
            number::decimal(-2.625, 2, 2, Rounding::HalfUp, Language::En),
            "-2.63"
        );
        assert_eq!(
            number::decimal(-2.625, 2, 2, Rounding::HalfEven, Language::En),
            "-2.62"
        );
        assert_eq!(
            number::decimal(-0.0, 0, usize::MAX, Rounding::HalfEven, Language::En),
            "-0"
        );
    }
}
