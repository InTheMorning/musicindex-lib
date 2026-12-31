//! The information sheet and the track row request (musicindex ADR 0167).

use crate::boost::record::nonblank;
use crate::boost::routes::{RouteEntry, RouteGroup, RoutePresentation, RouteSegment, shares_text};
use crate::feed_page::{
    TrackKey, read_track_batch, send_track_batch, track_batch_refused, track_image,
};
use crate::generated::{
    FeedDetailPage, FeedResponse, RouteResponse, SourceContributorClaimResponse,
    SourceEntityLinkResponse, TrackDetailPage, TrackResponse, ValueBlockResponse, VtsResponse,
};
use crate::request::{ListFailure, PagedRequest, Requests, Response};
use crate::url::{feed_path, in_group, is_private_key, njump_url, track_path, url};
use crate::{ListEffect, ListState, MediumGroup, NodeOptions, RowTarget};
use musicindex_language::{Language, Message, Value, credit_roles::role_name, number::percent};
use musicindex_publisher::link_state::{LinkMarker, LinkState};
use musicindex_relay_client::track_display::{SupportLink, support_link};
use std::collections::{HashSet, VecDeque};

pub(crate) const TRACK_INFORMATION_INCLUDE: &str =
    "source_links,source_contributors,value_blocks,value_time_splits,local_value_time_splits";

/// The sections of an information sheet
#[derive(Clone, Debug, PartialEq)]
pub struct InformationSheet {
    pub title: String,
    pub subject_title: String,
    pub links: Option<InformationLinks>,
    pub payments: Option<InformationPayments>,
    pub credits: Option<InformationCredits>,
}

/// A link with its label and copy text
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InformationLink {
    pub label: String,
    pub url: String,
    pub copy_text: String,
}

/// The links of the subject in display sequence
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InformationLinks {
    pub title: String,
    pub rows: Vec<InformationLink>,
    pub support_title: Option<String>,
    pub support_links: Vec<SupportLink>,
}

/// A recipient with its address and share texts
#[derive(Clone, Debug, PartialEq)]
pub struct PaymentRoute {
    pub name: String,
    pub full_address: String,
    pub short_address: String,
    pub type_text: String,
    pub shares_text: String,
    pub percentage_text: String,
    pub fee_percentage_text: Option<String>,
    pub fraction: f64,
    pub fee: bool,
    pub custom_key: Option<String>,
    pub custom_value: Option<String>,
}

/// The bar and groups of a read-only value block
#[derive(Clone, Debug, PartialEq)]
pub struct PaymentRoutes {
    pub segments: Vec<RouteSegment<PaymentRoute>>,
    pub accessibility_name: String,
    pub names_line: String,
    pub groups: Vec<RouteGroup<PaymentRoute>>,
    pub fee_note: Option<String>,
}

/// One value block of the subject
#[derive(Clone, Debug, PartialEq)]
pub struct InformationBlock {
    pub label: String,
    pub routes: PaymentRoutes,
    pub empty_text: Option<String>,
}

/// The recipients of a local or remote time split
#[derive(Clone, Debug, PartialEq)]
pub enum InformationSplitRecipients {
    Local {
        routes: PaymentRoutes,
    },
    Remote {
        title: String,
        artist: Option<String>,
        image_url: Option<String>,
        percentage_text: String,
        remote_start_time: Option<f64>,
        remote_start_text: Option<String>,
        status_text: Option<String>,
        target: Option<RowTarget>,
    },
}

/// One time range and its recipients
#[derive(Clone, Debug, PartialEq)]
pub struct InformationTimeSplit {
    pub start_time: f64,
    pub range_text: String,
    pub block_label: Option<String>,
    pub recipients: InformationSplitRecipients,
}

/// The value blocks and time splits of the subject
#[derive(Clone, Debug, PartialEq)]
pub struct InformationPayments {
    pub title: String,
    pub note: Option<String>,
    pub from_release: Option<String>,
    pub blocks: Vec<InformationBlock>,
    pub time_splits_title: Option<String>,
    pub time_splits: Vec<InformationTimeSplit>,
    pub copy_label: String,
    pub type_label: String,
    pub custom_key_label: String,
    pub custom_value_label: String,
}

/// One credit and the facts of its link
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InformationCredit {
    pub name: String,
    pub role_text: Option<String>,
    pub image_url: Option<String>,
    pub npub_url: Option<String>,
    pub npub_label: Option<String>,
    pub state: LinkState,
    pub marker: LinkMarker,
    pub label: String,
    pub help_text: String,
    pub target: Option<RowTarget>,
}

/// The credits in the sequence of the answer
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InformationCredits {
    pub title: String,
    pub rows: Vec<InformationCredit>,
}

fn url_key(url: &str) -> Option<String> {
    let parsed = ::url::Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let host = parsed.host_str()?;
    let mut key = host.strip_prefix("www.").unwrap_or(host).to_owned();
    if let Some(port) = parsed.port() {
        use std::fmt::Write;
        let _ = write!(key, ":{port}");
    }
    key.push_str(parsed.path().strip_suffix('/').unwrap_or(parsed.path()));
    if let Some(query) = parsed.query() {
        key.push('?');
        key.push_str(query);
    }
    Some(key.to_lowercase())
}

fn unique_url(seen: &mut HashSet<String>, url: &str) -> bool {
    url_key(url).is_some_and(|key| seen.insert(key))
}

fn ordered_links<'a>(
    links: &'a [SourceEntityLinkResponse],
    entity_type: &str,
    link_type: &str,
) -> Vec<&'a SourceEntityLinkResponse> {
    let mut ordered: Vec<_> = links
        .iter()
        .filter(|link| {
            link.entity_type == entity_type
                && (link.link_type == link_type
                    || (link_type == "website"
                        && entity_type == "track"
                        && link.link_type == "web_page"))
        })
        .collect();
    ordered.sort_by_key(|link| link.position);
    ordered
}

pub(crate) fn funding_links(
    links: &[SourceEntityLinkResponse],
    entity_type: &str,
) -> impl Iterator<Item = SupportLink> {
    let mut seen = HashSet::new();
    ordered_links(links, entity_type, "funding")
        .into_iter()
        .filter_map(move |link| {
            let url = link.url.as_deref()?;
            let link = support_link(url, link.label.as_deref())?;
            unique_url(&mut seen, url).then_some(link)
        })
}

#[derive(Debug, Default)]
struct LinkFacts {
    websites: Vec<SupportLink>,
    npub_url: Option<String>,
    rss: Option<String>,
    support: Vec<SupportLink>,
}

impl LinkFacts {
    fn new(links: &[SourceEntityLinkResponse], feed: Option<&FeedResponse>) -> Self {
        let kind = if feed.is_some() { "feed" } else { "track" };
        let mut seen = HashSet::new();
        let websites = ordered_links(links, kind, "website")
            .into_iter()
            .filter_map(|link| {
                let url = link.url.as_deref()?;
                let link = support_link(url, None)?;
                unique_url(&mut seen, url).then_some(link)
            })
            .collect();
        let npub_url = feed
            .and_then(|feed| {
                feed.source_ids
                    .iter()
                    .flatten()
                    .filter(|id| {
                        id.entity_type == "feed"
                            && id.scheme == "nostr_npub"
                            && !id.value.trim().is_empty()
                    })
                    .min_by_key(|id| id.position)
            })
            .map(|id| njump_url(&id.value))
            .filter(|url| unique_url(&mut seen, url));
        let rss = feed
            .map(|feed| feed.feed_url.as_str())
            .filter(|url| unique_url(&mut seen, url))
            .map(str::to_owned);
        let support = funding_links(links, kind)
            .filter(|link| unique_url(&mut seen, &link.url))
            .collect();
        Self {
            websites,
            npub_url,
            rss,
            support,
        }
    }

    fn view(&self, language: Language) -> Option<InformationLinks> {
        if self.websites.is_empty() && self.npub_url.is_none() && self.support.is_empty() {
            return None;
        }
        let row = |label, url: &String| InformationLink {
            label,
            url: url.clone(),
            copy_text: url.clone(),
        };
        let mut rows: Vec<_> = self
            .websites
            .iter()
            .map(|link| {
                row(
                    language.text(
                        Message::InfoWebsite,
                        &[("name", Value::Text(&link.shown_text))],
                    ),
                    &link.url,
                )
            })
            .collect();
        if let Some(url) = &self.npub_url {
            rows.push(row("Nostr".into(), url));
        }
        if let Some(url) = &self.rss {
            rows.push(row(language.text(Message::InfoRss, &[]), url));
        }
        Some(InformationLinks {
            title: language.text(Message::InformationLinks, &[]),
            rows,
            support_title: (!self.support.is_empty())
                .then(|| language.text(Message::InfoSupportLinks, &[])),
            support_links: self.support.clone(),
        })
    }
}

#[derive(Debug)]
struct CreditFacts {
    name: String,
    role: Option<String>,
    group_name: Option<String>,
    image_url: Option<String>,
    npub_url: Option<String>,
    state: LinkState,
    target: Option<RowTarget>,
}

impl From<&SourceContributorClaimResponse> for CreditFacts {
    fn from(credit: &SourceContributorClaimResponse) -> Self {
        let state = match credit.link_state.as_deref() {
            Some("confirmed") => LinkState::Confirmed,
            Some("role_from_release") => LinkState::RoleFromRelease,
            Some("claim") => LinkState::Claim,
            _ => LinkState::Name,
        };
        let target = if state == LinkState::Name {
            Some(RowTarget::Search {
                query: credit.name.clone(),
            })
        } else if credit
            .target_medium
            .as_deref()
            .is_some_and(|medium| medium.eq_ignore_ascii_case("publisher"))
        {
            credit
                .resolved_feed_guid
                .as_ref()
                .map(|guid| RowTarget::ArtistPublisher {
                    feed_guid: guid.clone(),
                    name: credit.name.clone(),
                })
        } else {
            None
        };
        Self {
            name: credit.name.clone(),
            role: credit.role.clone().filter(|role| !role.trim().is_empty()),
            group_name: credit.group_name.clone(),
            image_url: credit.img.clone().filter(|url| url_key(url).is_some()),
            npub_url: credit
                .npub
                .as_deref()
                .filter(|npub| !npub.trim().is_empty())
                .map(njump_url),
            state,
            target,
        }
    }
}

impl CreditFacts {
    fn view(&self, language: Language) -> InformationCredit {
        let role = self
            .role
            .as_deref()
            .map(|role| role_name(role, self.group_name.as_deref(), language));
        let role_text = match self.state {
            LinkState::Claim | LinkState::RoleFromRelease => Some(
                self.state
                    .row_text(role.as_deref().unwrap_or_default(), language),
            ),
            LinkState::Confirmed | LinkState::Name => role,
        };
        InformationCredit {
            name: self.name.clone(),
            role_text,
            image_url: self.image_url.clone(),
            npub_url: self.npub_url.clone(),
            npub_label: self.npub_url.as_ref().map(|_| "Nostr".into()),
            state: self.state,
            marker: self.state.marker(),
            label: self.state.label(language),
            help_text: self.state.help_text(language),
            target: self.target.clone(),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Recipient {
    name: Option<String>,
    address: String,
    kind: String,
    split: i64,
    fee: bool,
    custom_key: Option<String>,
    custom_value: Option<String>,
}

impl From<&RouteResponse> for Recipient {
    fn from(route: &RouteResponse) -> Self {
        Self {
            name: route.recipient_name.clone(),
            address: route.address.clone(),
            kind: route.route_type.clone(),
            split: route.split,
            fee: route.fee,
            custom_key: route.custom_key.clone(),
            custom_value: route.custom_value.clone(),
        }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "The shares method uses floating-point values"
)]
fn payment_routes(recipients: &[Recipient], language: Language) -> PaymentRoutes {
    let shares: Vec<_> = recipients
        .iter()
        .map(|route| Some(route.split as f64))
        .collect();
    let total = shares.iter().flatten().filter(|share| **share >= 0.0).sum();
    let percentages = musicindex_value::percentages(&shares);
    let entries: Vec<_> = recipients
        .iter()
        .zip(percentages)
        .map(|(route, percentage)| {
            let name = route
                .name
                .as_deref()
                .and_then(nonblank)
                .unwrap_or(&route.address)
                .to_owned();
            let type_text = match route.kind.as_str() {
                "lnaddress" => language.text(Message::BoostRouteAddress, &[]),
                "node" => language.text(Message::BoostRouteNode, &[]),
                _ => route.kind.clone(),
            };
            let split = route.split as f64;
            let percentage_text =
                percentage.map_or_else(|| "—".into(), |value| percent(value, language));
            let row = PaymentRoute {
                name: name.clone(),
                full_address: route.address.clone(),
                short_address: if route.kind == "lnaddress" {
                    route.address.clone()
                } else {
                    musicindex_value::short_address(&route.address)
                },
                type_text,
                shares_text: shares_text(split, total, language),
                percentage_text: percentage_text.clone(),
                fee_percentage_text: (route.fee && percentage.is_some()).then(|| {
                    language.text(
                        Message::InformationFeePercentage,
                        &[("percent", Value::Text(&percentage_text))],
                    )
                }),
                fraction: percentage.unwrap_or_default() / 100.0,
                fee: route.fee,
                custom_key: route.custom_key.clone(),
                custom_value: route.custom_value.clone(),
            };
            RouteEntry {
                row,
                name,
                fee: route.fee,
                split,
                percent: percentage.unwrap_or_default(),
                percentage_text,
            }
        })
        .collect();
    let RoutePresentation {
        segments,
        accessibility_name,
        names_line,
        groups,
    } = RoutePresentation::from_entries(&entries, language);
    let fees: Vec<_> = groups
        .iter()
        .flat_map(|group| &group.rows)
        .filter(|row| row.fee)
        .map(|row| {
            language.text(
                Message::BoostRouteName,
                &[
                    ("name", Value::Text(&row.name)),
                    ("percent", Value::Text(&row.percentage_text)),
                ],
            )
        })
        .collect();
    let fee_note = (!fees.is_empty()).then(|| {
        language.text(
            Message::InformationFeeNote,
            &[
                (
                    "count",
                    Value::Count(i64::try_from(fees.len()).unwrap_or(i64::MAX)),
                ),
                ("fees", Value::Text(&fees.join(", "))),
            ],
        )
    });
    PaymentRoutes {
        segments,
        accessibility_name,
        names_line,
        groups,
        fee_note,
    }
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Blocks(Vec<Block>);

#[derive(Debug, PartialEq)]
struct Block {
    index: Option<i64>,
    kind: Option<String>,
    method: Option<String>,
    recipients: Vec<Recipient>,
}

impl Blocks {
    pub(crate) fn new(blocks: &[ValueBlockResponse]) -> Self {
        let mut blocks: Vec<_> = blocks
            .iter()
            .map(|block| Block {
                index: block.block_index,
                kind: block.value_type.clone(),
                method: block.value_method.clone(),
                recipients: block.recipients.iter().map(Recipient::from).collect(),
            })
            .collect();
        blocks.sort_by_key(|block| block.index);
        Self(blocks)
    }

    fn has_recipient(&self) -> bool {
        self.0.iter().any(|block| !block.recipients.is_empty())
    }
}

fn block_label(
    kind: Option<&str>,
    method: Option<&str>,
    index: Option<i64>,
    language: Language,
) -> String {
    let kind = match kind {
        Some("lightning") => "Lightning".into(),
        Some("usdc") => "USDC".into(),
        Some(kind) => kind.to_owned(),
        None if index.is_none() => return "Lightning".into(),
        None => language.text(Message::InformationTypeNotStated, &[]),
    };
    method
        .filter(|method| !method.is_empty())
        .map_or_else(|| kind.clone(), |method| format!("{kind} ({method})"))
}

#[derive(Debug)]
struct RemoteSplit {
    title: Option<String>,
    chapter_title: Option<String>,
    title_message: Option<Message>,
    artist: Option<String>,
    image_url: Option<String>,
    percentage: f64,
    remote_start_time: Option<f64>,
    status: Option<Message>,
    target: Option<RowTarget>,
}

impl RemoteSplit {
    fn read_key(&self) -> Option<(&str, Option<&str>)> {
        let (feed, track) = match (&self.title_message, &self.target) {
            (
                Some(Message::RowTrack),
                Some(RowTarget::Track {
                    feed_guid,
                    track_guid,
                    ..
                }),
            ) => (feed_guid.as_str(), Some(track_guid.as_str())),
            (Some(Message::RowRelease), Some(RowTarget::Release { feed_guid, .. })) => {
                (feed_guid.as_str(), None)
            }
            _ => return None,
        };
        (!feed.trim().is_empty() && !is_private_key(feed) && !track.is_some_and(is_private_key))
            .then_some((feed, track))
    }

    fn set_track(&mut self, track: &TrackResponse) {
        self.title_message = None;
        self.title = Some(track.title.clone());
        self.artist.clone_from(&track.release_artist);
        self.image_url = track_image(track);
        self.target = Some(RowTarget::Track {
            feed_guid: track.feed_guid.clone(),
            track_guid: track.track_guid.clone(),
            title: track.title.clone(),
        });
    }

    fn set_release(&mut self, feed: Option<&FeedResponse>) {
        self.status = match (&self.target, feed) {
            (Some(RowTarget::Track { .. }), _) => Some(Message::RowTrackNotIndexed),
            (_, None) => Some(Message::InformationFeedNotIndexed),
            _ => None,
        };
        self.title_message = None;
        self.title = feed.map(|feed| feed.title.clone());
        self.artist = feed.and_then(|feed| feed.release_artist.clone());
        self.image_url = feed.and_then(|feed| feed.image_url.clone());
        self.target = feed.map(|feed| RowTarget::Release {
            feed_guid: feed.feed_guid.clone(),
            title: feed.title.clone(),
        });
    }
}

#[derive(Debug)]
enum SplitRecipients {
    Remote(RemoteSplit),
    Local(Vec<Recipient>),
}

#[derive(Debug)]
struct Split {
    start_time: f64,
    duration: Option<f64>,
    kind: Option<String>,
    method: Option<String>,
    recipients: SplitRecipients,
}

fn split_chapter_title(split: &VtsResponse) -> Option<String> {
    split
        .chapter_title
        .as_ref()
        .filter(|title| !title.is_empty() && split.remote_track_title.is_none())
        .cloned()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "The API also gives seconds as floating-point values"
)]
fn track_splits(track: &TrackResponse, group: MediumGroup) -> Vec<Split> {
    let mut splits: Vec<_> = track
        .value_time_splits
        .iter()
        .flatten()
        .map(|split| {
            let feed_guid = split.remote_feed_guid.clone();
            let title = split
                .remote_track_title
                .as_ref()
                .or(split.remote_feed_title.as_ref())
                .cloned();
            let target = match (&split.remote_track_guid, &split.remote_feed_title, group) {
                (Some(track_guid), _, MediumGroup::Music) => Some(RowTarget::Track {
                    feed_guid,
                    track_guid: track_guid.clone(),
                    title: title.clone().unwrap_or_default(),
                }),
                (Some(track_guid), _, MediumGroup::Podcast) => Some(RowTarget::Episode {
                    feed_guid,
                    track_guid: track_guid.clone(),
                    title: title.clone().unwrap_or_default(),
                }),
                (None, Some(title), MediumGroup::Music) => Some(RowTarget::Release {
                    feed_guid,
                    title: title.clone(),
                }),
                (None, Some(title), MediumGroup::Podcast) => Some(RowTarget::Show {
                    feed_guid,
                    title: title.clone(),
                }),
                (None, None, MediumGroup::Podcast) if !split.remote_item_guid.is_empty() => {
                    Some(RowTarget::Track {
                        feed_guid,
                        track_guid: split.remote_item_guid.clone(),
                        title: title.clone().unwrap_or_default(),
                    })
                }
                (None, None, MediumGroup::Podcast) => Some(RowTarget::Release {
                    feed_guid,
                    title: title.clone().unwrap_or_default(),
                }),
                (None, None, MediumGroup::Music) => None,
            };
            let title_message = match (&target, group) {
                (Some(RowTarget::Track { .. }), MediumGroup::Podcast) => Some(Message::RowTrack),
                (Some(RowTarget::Release { .. }), MediumGroup::Podcast) => {
                    Some(Message::RowRelease)
                }
                _ => None,
            };
            let status = if title_message.is_some() {
                None
            } else if split.remote_track_guid.is_none() && !split.remote_item_guid.is_empty() {
                Some(Message::RowTrackNotIndexed)
            } else if target.is_none() {
                Some(Message::InformationFeedNotIndexed)
            } else {
                None
            };
            Split {
                start_time: split.start_time,
                duration: split
                    .duration
                    .or(split.duration_secs.map(|seconds| seconds as f64)),
                kind: split.value_type.clone(),
                method: split.value_method.clone(),
                recipients: SplitRecipients::Remote(RemoteSplit {
                    title,
                    chapter_title: split_chapter_title(split),
                    title_message,
                    artist: split.remote_release_artist.clone(),
                    image_url: split
                        .remote_track_image_url
                        .clone()
                        .or_else(|| split.remote_feed_image_url.clone()),
                    percentage: split.remote_percentage.unwrap_or(100.0),
                    remote_start_time: split.remote_start_time,
                    status,
                    target,
                }),
            }
        })
        .collect();
    splits.extend(
        track
            .local_value_time_splits
            .iter()
            .flatten()
            .map(|split| Split {
                start_time: split.start_time,
                duration: split.duration,
                kind: split.value_type.clone(),
                method: split.value_method.clone(),
                recipients: SplitRecipients::Local(
                    split.recipients.iter().map(Recipient::from).collect(),
                ),
            }),
    );
    splits.sort_by(|a, b| a.start_time.total_cmp(&b.start_time));
    splits
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "A time label uses whole, nonnegative seconds"
)]
fn time_text(seconds: f64) -> String {
    let seconds = seconds.max(0.0).floor() as u64;
    let hours = seconds / 3600;
    let minutes = seconds % 3600 / 60;
    let seconds = seconds % 60;
    if hours == 0 {
        format!("{minutes}:{seconds:02}")
    } else {
        format!("{hours}:{minutes:02}:{seconds:02}")
    }
}

impl Split {
    fn view(&self, track_duration: Option<f64>, language: Language) -> InformationTimeSplit {
        let start = time_text(self.start_time);
        let range_text = match self.duration {
            None => language.text(
                Message::InformationFromTime,
                &[("time", Value::Text(&start))],
            ),
            Some(duration) => {
                let end = self.start_time + duration;
                let end = if track_duration.is_some_and(|total| total > 0.0 && end >= total) {
                    language.text(Message::InformationEnd, &[])
                } else {
                    time_text(end)
                };
                format!("{start}–{end}")
            }
        };
        let recipients = match &self.recipients {
            SplitRecipients::Local(recipients) => InformationSplitRecipients::Local {
                routes: payment_routes(recipients, language),
            },
            SplitRecipients::Remote(remote) => {
                let chapter_title = remote
                    .chapter_title
                    .as_ref()
                    .filter(|_| remote.status == Some(Message::RowTrackNotIndexed));
                let status_text = remote.status.map(|status| {
                    let state = language.text(status, &[]);
                    if chapter_title.is_some() {
                        language.text(
                            Message::InformationFromChapters,
                            &[("state", Value::Text(&state))],
                        )
                    } else {
                        state
                    }
                });
                InformationSplitRecipients::Remote {
                    title: chapter_title
                        .cloned()
                        .or_else(|| {
                            remote
                                .title_message
                                .map(|message| language.text(message, &[]))
                        })
                        .or_else(|| remote.title.clone())
                        .or_else(|| status_text.clone())
                        .unwrap_or_default(),
                    artist: remote.artist.clone(),
                    image_url: remote.image_url.clone(),
                    percentage_text: percent(remote.percentage, language),
                    remote_start_time: remote.remote_start_time,
                    remote_start_text: remote.remote_start_time.map(|start| {
                        language.text(
                            Message::InformationRemoteStart,
                            &[("time", Value::Text(&time_text(start)))],
                        )
                    }),
                    status_text,
                    target: remote.target.clone(),
                }
            }
        };
        InformationTimeSplit {
            start_time: self.start_time,
            range_text,
            block_label: self
                .kind
                .as_deref()
                .filter(|kind| *kind != "lightning")
                .map(|kind| block_label(Some(kind), self.method.as_deref(), None, language)),
            recipients,
        }
    }
}

const SPLIT_READ_LIMIT: usize = 60;

#[derive(Debug)]
pub(crate) struct SplitReads {
    request: PagedRequest,
    tracks: VecDeque<(TrackKey, Vec<usize>)>,
    releases: VecDeque<(String, Vec<usize>)>,
    failed_tracks: VecDeque<(TrackKey, Vec<usize>)>,
    failed_releases: VecDeque<(String, Vec<usize>)>,
    retry_failed: bool,
    remaining: usize,
    /// The request that is open is a batch request.
    in_batch: bool,
    batch_refused: bool,
}

impl SplitReads {
    pub(crate) fn new(data: &InformationData, group: MediumGroup) -> Option<Self> {
        if group != MediumGroup::Podcast {
            return None;
        }
        let mut reads = Self {
            request: PagedRequest::new(true),
            tracks: VecDeque::new(),
            releases: VecDeque::new(),
            failed_tracks: VecDeque::new(),
            failed_releases: VecDeque::new(),
            retry_failed: false,
            remaining: SPLIT_READ_LIMIT,
            in_batch: false,
            batch_refused: false,
        };
        for (index, split) in data.splits.iter().enumerate() {
            let SplitRecipients::Remote(remote) = &split.recipients else {
                continue;
            };
            match remote.read_key() {
                Some((feed, Some(track))) => {
                    if let Some((_, rows)) = reads
                        .tracks
                        .iter_mut()
                        .find(|((f, t), _)| f == feed && t == track)
                    {
                        rows.push(index);
                    } else if reads.remaining > 0 {
                        reads
                            .tracks
                            .push_back(((feed.into(), track.into()), vec![index]));
                        reads.remaining -= 1;
                    }
                }
                Some((feed, None)) => reads.add_release(feed, vec![index]),
                None => {}
            }
        }
        (reads.remaining < SPLIT_READ_LIMIT).then_some(reads)
    }

    // All song reads go first. A release read can serve both types of row.
    fn add_release(&mut self, feed: &str, rows: Vec<usize>) {
        // A release that got no answer is read at the next resume, and not before it.
        let mut releases = self.releases.iter_mut().chain(&mut self.failed_releases);
        if let Some((_, existing)) = releases.find(|(key, _)| key == feed) {
            existing.extend(rows);
        } else if self.remaining > 0 {
            self.releases.push_back((feed.into(), rows));
            self.remaining -= 1;
        }
    }

    pub(crate) fn waiting(&self) -> bool {
        self.request.waiting()
    }

    pub(crate) fn sending(&self, request: u64) -> bool {
        self.request.sending(request)
    }

    pub(crate) fn send(
        &mut self,
        base: &str,
        options: &NodeOptions,
        requests: &mut Requests,
        effects: &mut Vec<ListEffect>,
    ) {
        if !self.waiting() {
            return;
        }
        if let Some(((feed, track), _)) = self.tracks.front() {
            let batch = if self.request.repeating_transport() {
                self.in_batch
            } else {
                options.track_batch && !self.batch_refused
            };
            if batch {
                send_track_batch(
                    requests,
                    &mut self.request,
                    base,
                    MediumGroup::Music,
                    self.tracks.iter().map(|(key, _)| key),
                    &[],
                    effects,
                );
            } else {
                requests.send(
                    &mut self.request,
                    |_| url(base, &track_path(feed, track), &[]),
                    effects,
                );
            }
            if !self.request.waiting() {
                self.in_batch = batch;
            }
        } else if let Some((feed, _)) = self.releases.front() {
            requests.send(
                &mut self.request,
                |_| url(base, &feed_path(feed), &[]),
                effects,
            );
        }
    }

    fn next(&mut self) {
        self.in_batch = false;
        self.restore_failed();
        self.request = PagedRequest::new(!self.tracks.is_empty() || !self.releases.is_empty());
    }

    pub(crate) fn network_failed(&mut self, requests: &Requests, effects: &mut Vec<ListEffect>) {
        requests.network_failed(&mut self.request, effects);
        if !self.request.transport_failed() {
            return;
        }
        // Restore earlier failures before this read enters the record.
        let mut tracks = VecDeque::new();
        let mut release = None;
        if self.in_batch {
            tracks = std::mem::take(&mut self.tracks);
        } else if let Some(track) = self.tracks.pop_front() {
            tracks.push_back(track);
        } else {
            release = self.releases.pop_front();
        }
        self.next();
        self.failed_tracks.append(&mut tracks);
        self.failed_releases.extend(release);
    }

    pub(crate) fn retry_transport(&mut self) {
        if self.failed_tracks.is_empty() && self.failed_releases.is_empty() {
            return;
        }
        self.retry_failed = true;
        if self.request.idle() {
            self.next();
        }
    }

    fn restore_failed(&mut self) {
        if std::mem::take(&mut self.retry_failed) {
            self.tracks.append(&mut self.failed_tracks);
            self.releases.append(&mut self.failed_releases);
        }
    }

    pub(crate) fn response(
        &mut self,
        data: &mut InformationData,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if self.in_batch {
            if track_batch_refused(response.status) {
                self.batch_refused = true;
                self.next();
                return;
            }
            let answers = read_track_batch(
                requests,
                &mut self.request,
                response,
                self.tracks.iter().map(|(key, _)| key),
                effects,
            );
            if self.request.waiting() {
                return;
            }
            let tracks = std::mem::take(&mut self.tracks);
            for (((feed, track), rows), answer) in
                tracks.into_iter().zip(answers.into_iter().flatten())
            {
                self.apply_track(data, &feed, &track, rows, answer.track.as_ref());
            }
        } else if !self.tracks.is_empty() {
            let answer = requests.response::<TrackDetailPage>(
                &mut self.request,
                response,
                ListFailure::Unavailable,
                effects,
            );
            if self.request.waiting() {
                return;
            }
            if let Some(((feed, track), rows)) = self.tracks.pop_front()
                && (response.status == 404 || answer.is_some())
            {
                self.apply_track(
                    data,
                    &feed,
                    &track,
                    rows,
                    answer.as_ref().and_then(|tracks| tracks.first()),
                );
            }
        } else {
            let answer = requests.response::<FeedDetailPage>(
                &mut self.request,
                response,
                ListFailure::Unavailable,
                effects,
            );
            if self.request.waiting() {
                return;
            }
            if let Some((feed, rows)) = self.releases.pop_front() {
                let answer = answer.as_ref().and_then(|feeds| feeds.first());
                if response.status == 404 || answer.is_some_and(|answer| answer.feed_guid == feed) {
                    for index in rows {
                        data.remote_split(index).set_release(answer);
                    }
                }
            }
        }
        self.next();
    }

    fn apply_track(
        &mut self,
        data: &mut InformationData,
        feed: &str,
        track: &str,
        rows: Vec<usize>,
        answer: Option<&TrackResponse>,
    ) {
        match answer {
            None => self.add_release(feed, rows),
            Some(answer) if answer.feed_guid == feed && answer.track_guid == track => {
                for index in rows {
                    data.remote_split(index).set_track(answer);
                }
            }
            Some(_) => {}
        }
    }
}

#[derive(Debug)]
pub(crate) struct InformationData {
    title: String,
    links: LinkFacts,
    credits: Vec<CreditFacts>,
    pub(crate) blocks: Blocks,
    splits: Vec<Split>,
    duration: Option<f64>,
    publisher: bool,
}

impl InformationData {
    fn remote_split(&mut self, index: usize) -> &mut RemoteSplit {
        let SplitRecipients::Remote(remote) = &mut self.splits[index].recipients else {
            unreachable!("a split read uses remote row indices");
        };
        remote
    }

    pub(crate) fn feed(feed: &FeedResponse) -> Self {
        Self {
            title: feed.title.clone(),
            links: LinkFacts::new(feed.source_links.as_deref().unwrap_or_default(), Some(feed)),
            credits: feed
                .source_contributors
                .iter()
                .flatten()
                .map(CreditFacts::from)
                .collect(),
            blocks: Blocks::new(feed.value_blocks.as_deref().unwrap_or_default()),
            splits: Vec::new(),
            duration: None,
            publisher: feed
                .raw_medium
                .as_deref()
                .is_some_and(|medium| medium.eq_ignore_ascii_case("publisher")),
        }
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "The split range uses floating-point seconds"
    )]
    pub(crate) fn track(track: &TrackResponse, group: MediumGroup) -> Self {
        Self {
            title: track.title.clone(),
            links: LinkFacts::new(track.source_links.as_deref().unwrap_or_default(), None),
            credits: track
                .source_contributors
                .iter()
                .flatten()
                .map(CreditFacts::from)
                .collect(),
            blocks: Blocks::new(track.value_blocks.as_deref().unwrap_or_default()),
            splits: track_splits(track, group),
            duration: track.duration_secs.map(|seconds| seconds as f64),
            publisher: false,
        }
    }

    fn payments(
        &self,
        release_blocks: Option<&Blocks>,
        language: Language,
    ) -> Option<InformationPayments> {
        let has_recipient = self.blocks.has_recipient();
        if !has_recipient
            && !self.splits.iter().any(|split| match &split.recipients {
                SplitRecipients::Remote(_) => true,
                SplitRecipients::Local(routes) => !routes.is_empty(),
            })
        {
            return None;
        }
        let text = |message| language.text(message, &[]);
        Some(InformationPayments {
            title: text(Message::InformationPayments),
            note: (self.publisher && !self.blocks.0.is_empty())
                .then(|| text(Message::InformationPublisherNote)),
            from_release: (has_recipient && release_blocks == Some(&self.blocks))
                .then(|| text(Message::InformationFromRelease)),
            blocks: self
                .blocks
                .0
                .iter()
                .map(|block| InformationBlock {
                    label: block_label(
                        block.kind.as_deref(),
                        block.method.as_deref(),
                        block.index,
                        language,
                    ),
                    routes: payment_routes(&block.recipients, language),
                    empty_text: block
                        .recipients
                        .is_empty()
                        .then(|| text(Message::InformationNoRecipient)),
                })
                .collect(),
            time_splits_title: (!self.splits.is_empty())
                .then(|| text(Message::InformationValueTimeSplits)),
            time_splits: self
                .splits
                .iter()
                .map(|split| split.view(self.duration, language))
                .collect(),
            copy_label: text(Message::InformationCopy),
            type_label: text(Message::InformationType),
            custom_key_label: text(Message::InformationCustomKey),
            custom_value_label: text(Message::InformationCustomValue),
        })
    }

    pub(crate) fn view(
        &self,
        release_blocks: Option<&Blocks>,
        language: Language,
    ) -> Option<InformationSheet> {
        let links = self.links.view(language);
        let payments = self.payments(release_blocks, language);
        let credits = (!self.credits.is_empty()).then(|| InformationCredits {
            title: language.text(Message::InformationCredits, &[]),
            rows: self
                .credits
                .iter()
                .map(|credit| credit.view(language))
                .collect(),
        });
        (links.is_some() || payments.is_some() || credits.is_some()).then(|| InformationSheet {
            title: language.text(Message::InformationTitle, &[]),
            subject_title: self.title.clone(),
            links,
            payments,
            credits,
        })
    }
}

/// Gives the information sheet of a feed answer
#[must_use]
pub fn feed_information(feed: &FeedResponse, language: Language) -> Option<InformationSheet> {
    InformationData::feed(feed).view(None, language)
}

/// Gives the information sheet of a track answer
#[must_use]
pub fn track_information(
    track: &TrackResponse,
    release: Option<&FeedResponse>,
    group: MediumGroup,
    language: Language,
) -> Option<InformationSheet> {
    let blocks = release.map(|feed| Blocks::new(feed.value_blocks.as_deref().unwrap_or_default()));
    InformationData::track(track, group).view(blocks.as_ref(), language)
}

/// An event of the information sheet of a track row
#[derive(Clone, Debug)]
pub enum TrackInformationEvent {
    NodeOptions {
        options: NodeOptions,
    },
    Open {
        feed_guid: String,
        track_guid: String,
        group: MediumGroup,
    },
    Response {
        request: u64,
        status: u16,
        retry_after: Option<String>,
        body: Vec<u8>,
        now_ms: u64,
    },
    NetworkFailed {
        request: u64,
    },
    Clock {
        now_ms: u64,
    },
    Closed,
    AppPaused,
    AppResumed {
        now_ms: u64,
    },
}

/// The sheet, request state and texts of the track row entry
#[derive(Clone, Debug, PartialEq)]
pub struct TrackInformationView {
    pub title: String,
    pub state: ListState,
    pub sheet: Option<InformationSheet>,
    pub empty_text: Option<String>,
    pub retry_text: Option<String>,
}

#[derive(Debug)]
struct OpenTrack {
    feed_guid: String,
    track_guid: String,
    group: MediumGroup,
    request: PagedRequest,
    data: Option<InformationData>,
    release_blocks: Option<Blocks>,
    split_reads: Option<SplitReads>,
}

impl OpenTrack {
    fn waiting(&self) -> bool {
        self.request.waiting() || self.split_reads.as_ref().is_some_and(SplitReads::waiting)
    }

    fn send(
        &mut self,
        base_url: &str,
        options: &NodeOptions,
        requests: &mut Requests,
        effects: &mut Vec<ListEffect>,
    ) {
        if self.request.idle() {
            if let Some(reads) = &mut self.split_reads {
                reads.send(base_url, options, requests, effects);
            }
            return;
        }
        requests.send(
            &mut self.request,
            |_| {
                let (path, include) = if self.data.is_some() {
                    (feed_path(&self.feed_guid), "value_blocks")
                } else {
                    (
                        track_path(&self.feed_guid, &self.track_guid),
                        TRACK_INFORMATION_INCLUDE,
                    )
                };
                url(
                    base_url,
                    &in_group(self.group, &path),
                    &[("include", include.into())],
                )
            },
            effects,
        );
    }

    fn response(
        &mut self,
        requests: &mut Requests,
        response: Response<'_>,
        effects: &mut Vec<ListEffect>,
    ) {
        if self.data.is_none() {
            if let Some(track) = requests
                .response::<TrackDetailPage>(
                    &mut self.request,
                    response,
                    ListFailure::Unavailable,
                    effects,
                )
                .and_then(|mut tracks| tracks.pop())
            {
                if track.feed_guid != self.feed_guid || track.track_guid != self.track_guid {
                    self.request.fail(ListFailure::Unavailable);
                    return;
                }
                let data = InformationData::track(&track, self.group);
                self.request = PagedRequest::new(data.blocks.has_recipient());
                self.split_reads = SplitReads::new(&data, self.group);
                self.data = Some(data);
            }
        } else if let Some(feed) = requests
            .response::<FeedDetailPage>(
                &mut self.request,
                response,
                ListFailure::Unavailable,
                effects,
            )
            .and_then(|mut feeds| feeds.pop())
        {
            if feed.feed_guid != self.feed_guid {
                self.request.fail(ListFailure::Unavailable);
                return;
            }
            self.release_blocks = Some(Blocks::new(
                feed.value_blocks.as_deref().unwrap_or_default(),
            ));
        }
    }
}

/// The request state of the information sheet of a track row
#[derive(Debug)]
pub struct TrackInformation {
    base_url: String,
    requests: Requests,
    options: NodeOptions,
    open: Option<OpenTrack>,
}

impl TrackInformation {
    /// Makes a closed sheet
    #[must_use]
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.into(),
            requests: Requests::default(),
            options: NodeOptions::default(),
            open: None,
        }
    }

    /// Applies an event and gives the effects for the app
    pub fn update(&mut self, event: TrackInformationEvent) -> Vec<ListEffect> {
        let mut effects = Vec::new();
        let waiting = self.open.as_ref().is_some_and(OpenTrack::waiting);
        match event {
            TrackInformationEvent::NodeOptions { options } => self.options = options,
            TrackInformationEvent::Open {
                feed_guid,
                track_guid,
                group,
            } => {
                self.open_track(feed_guid, track_guid, group);
                self.requests.wake(
                    self.open.as_ref().is_some_and(OpenTrack::waiting),
                    &mut effects,
                );
            }
            TrackInformationEvent::Response {
                request,
                status,
                retry_after,
                body,
                now_ms,
            } => {
                let Some(open) = &mut self.open else {
                    return effects;
                };
                let response = Response {
                    status,
                    retry_after: retry_after.as_deref(),
                    body: &body,
                    now_ms,
                };
                if open.request.sending(request) {
                    open.response(&mut self.requests, response, &mut effects);
                } else if let Some(reads) = open
                    .split_reads
                    .as_mut()
                    .filter(|reads| reads.sending(request))
                    && let Some(data) = &mut open.data
                {
                    reads.response(data, &mut self.requests, response, &mut effects);
                } else {
                    return effects;
                }
            }
            TrackInformationEvent::NetworkFailed { request } => {
                let Some(open) = &mut self.open else {
                    return effects;
                };
                if open.request.sending(request) {
                    self.requests
                        .network_failed(&mut open.request, &mut effects);
                } else if let Some(reads) = open
                    .split_reads
                    .as_mut()
                    .filter(|reads| reads.sending(request))
                {
                    reads.network_failed(&self.requests, &mut effects);
                } else {
                    return effects;
                }
            }
            TrackInformationEvent::Clock { now_ms } => {
                self.requests.clock(now_ms, waiting, &mut effects);
            }
            TrackInformationEvent::AppResumed { now_ms } => {
                if let Some(open) = &mut self.open {
                    open.request.retry_transport();
                    if let Some(reads) = &mut open.split_reads {
                        reads.retry_transport();
                    }
                }
                let waiting = self.open.as_ref().is_some_and(OpenTrack::waiting);
                self.requests.resume(now_ms, waiting, &mut effects);
            }
            TrackInformationEvent::AppPaused => {
                self.requests.pause_app();
                return effects;
            }
            TrackInformationEvent::Closed => {
                self.open = None;
                return effects;
            }
        }
        if let Some(open) = &mut self.open {
            open.send(
                &self.base_url,
                &self.options,
                &mut self.requests,
                &mut effects,
            );
        }
        effects
    }

    fn open_track(&mut self, feed_guid: String, track_guid: String, group: MediumGroup) {
        if feed_guid.trim().is_empty()
            || track_guid.trim().is_empty()
            || is_private_key(&feed_guid)
            || is_private_key(&track_guid)
        {
            self.open = None;
        } else if let Some(open) = self.open.as_mut().filter(|open| {
            open.feed_guid == feed_guid && open.track_guid == track_guid && open.group == group
        }) {
            open.request.retry();
        } else {
            self.open = Some(OpenTrack {
                feed_guid,
                track_guid,
                group,
                request: PagedRequest::new(true),
                data: None,
                release_blocks: None,
                split_reads: None,
            });
        }
    }

    /// Gives the state and texts in the language of the app
    #[must_use]
    pub fn view(&self, language: Language) -> TrackInformationView {
        let state = self.open.as_ref().map_or(ListState::Idle, |open| {
            self.requests.state(&open.request).view(language)
        });
        let data = self.open.as_ref().and_then(|open| {
            open.data
                .as_ref()
                .map(|data| (data, open.release_blocks.as_ref()))
        });
        let sheet = if state == ListState::Idle {
            data.and_then(|(data, blocks)| data.view(blocks, language))
        } else {
            None
        };
        TrackInformationView {
            title: language.text(Message::InformationTitle, &[]),
            empty_text: (state == ListState::Idle && data.is_some() && sheet.is_none())
                .then(|| language.text(Message::InformationEmpty, &[])),
            retry_text: matches!(state, ListState::Failed { .. })
                .then(|| language.text(Message::InformationTryAgain, &[])),
            state,
            sheet,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_resume_preserves_the_open_read_until_its_answer() {
        let mut data = InformationData {
            title: "Episode".into(),
            links: LinkFacts::new(&[], None),
            credits: vec![],
            blocks: Blocks::new(&[]),
            splits: vec![],
            duration: None,
            publisher: false,
        };
        let mut reads = SplitReads {
            request: PagedRequest::new(true),
            tracks: ["failed", "open", "next"]
                .map(|track| (("album".into(), track.into()), vec![]))
                .into(),
            releases: VecDeque::new(),
            failed_tracks: VecDeque::new(),
            failed_releases: VecDeque::new(),
            retry_failed: false,
            remaining: SPLIT_READ_LIMIT - 3,
            in_batch: false,
            batch_refused: false,
        };
        let mut requests = Requests::default();
        let mut effects = vec![];
        let base = "https://node.example";
        let options = NodeOptions::default();

        for request in 1..=2 {
            reads.send(base, &options, &mut requests, &mut effects);
            assert_eq!(
                std::mem::take(&mut effects),
                [ListEffect::Send {
                    request,
                    url: format!("{base}/v1/feeds/album/tracks/failed"),
                    body: None,
                }]
            );
            reads.network_failed(&requests, &mut effects);
        }
        reads.send(base, &options, &mut requests, &mut effects);
        assert_eq!(
            std::mem::take(&mut effects),
            [ListEffect::Send {
                request: 3,
                url: format!("{base}/v1/feeds/album/tracks/open"),
                body: None,
            }]
        );

        reads.retry_transport();
        reads.send(base, &options, &mut requests, &mut effects);
        assert_eq!(effects, [] as [ListEffect; 0]);
        assert_eq!(
            reads
                .tracks
                .iter()
                .map(|((_, track), _)| track.as_str())
                .collect::<Vec<_>>(),
            ["open", "next"]
        );

        reads.response(
            &mut data,
            &mut requests,
            Response {
                status: 500,
                retry_after: None,
                body: b"",
                now_ms: 0,
            },
            &mut effects,
        );
        assert_eq!(
            reads
                .tracks
                .iter()
                .map(|((_, track), _)| track.as_str())
                .collect::<Vec<_>>(),
            ["next", "failed"]
        );
        assert_eq!(reads.failed_tracks, [] as [(TrackKey, Vec<usize>); 0]);
    }

    #[test]
    fn a_track_with_no_answer_row_joins_the_failed_read_of_its_release() {
        let mut reads = SplitReads {
            request: PagedRequest::new(true),
            tracks: VecDeque::new(),
            releases: VecDeque::new(),
            failed_tracks: VecDeque::new(),
            failed_releases: [("album".into(), vec![0])].into(),
            retry_failed: false,
            remaining: SPLIT_READ_LIMIT - 2,
            in_batch: false,
            batch_refused: false,
        };
        reads.add_release("album", vec![1]);
        assert!(reads.releases.is_empty());
        assert_eq!(reads.failed_releases, [("album".into(), vec![0, 1])]);
    }
}
