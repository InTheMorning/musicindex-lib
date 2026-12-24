// The query text of the Music Index apps, for the website (musicindex ADR 0049).
//
// The crate musicindex-search is the same code in Rust, and the two pass
// search/cases/query-text-cases.json. A difference between them is a defect.
// The module runs in a browser with no build step and no dependency. It has no
// I/O. The website sends the requests with its own fetch code.
//
// createQueryText takes other rules, so a test can replace one rule at a time
// and find what the cases catch. The website uses the default rules.

const WHITE_SPACE = /[\t-\r \u0085\u00A0\u1680\u2000-\u200A\u2028\u2029\u202F\u205F\u3000]/;
const ALPHANUMERIC = /[\p{Alphabetic}\p{N}]/u;
const U32_MAX = 4294967295n;
const U64_MAX = 18446744073709551615n;

export const defaultRules = {
  isSpace: (ch) => WHITE_SPACE.test(ch),
  lowerAscii: (text) => text.replace(/[A-Z]/g, (ch) => ch.toLowerCase()),
  isAlphanumeric: (text) => ALPHANUMERIC.test(text),
  validDay: (year, month, day) => {
    if (month < 1 || month > 12 || day < 1) return false;
    const leap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
    return day <= [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1];
  },
  readNumber: (text) => {
    if (!/^[0-9]+$/.test(text)) return null;
    const value = BigInt(text);
    return value <= U64_MAX ? value : null;
  },
};

// BEGIN TEXTS
const TEXTS = {
  "en": {
    "kind-album": "Album",
    "kind-ep": "EP",
    "kind-single": "Single",
    "search-field-artist-values": "an artist name",
    "search-field-artist-description": "The track artist or the album artist",
    "search-field-artist-placeholder": "artist name",
    "search-field-title-values": "a title",
    "search-field-title-description": "The track title or the release title",
    "search-field-title-placeholder": "track title",
    "search-field-release-values": "a release title",
    "search-field-release-description": "The release title",
    "search-field-release-placeholder": "release title",
    "search-field-kind-description": "The release kind. Use commas for more than one kind",
    "search-field-in-description": "Search only the Library or only the Index",
    "search-field-date-values": "a date or a month",
    "search-field-after-description": "Released on this date or after it",
    "search-field-before-description": "Released on this date or before it",
    "search-field-duration-description": "The track duration",
    "search-field-host-values": "a host name",
    "search-field-host-description": "The host of the feed URL",
    "search-field-host-placeholder": "host name",
    "search-field-role-description": "The role of a publisher feed",
    "search-field-is-description": "The Library state of the track",
    "search-field-playlist-values": "a playlist name",
    "search-field-playlist-description": "The tracks of a playlist",
    "search-field-playlist-placeholder": "playlist name",
    "search-field-has-description": "A value split or an image of its own",
    "search-value-album": "A release with many tracks",
    "search-value-ep": "A short release",
    "search-value-single": "A release with one track",
    "search-value-playlist": "A playlist feed",
    "search-value-artist": "An artist feed",
    "search-value-label": "A label feed",
    "search-value-curator": "A curator feed",
    "search-value-library": "Only the Library",
    "search-value-index": "Only Music Index",
    "search-value-downloaded": "Each track is downloaded",
    "search-value-partial": "Some tracks are downloaded",
    "search-value-ready": "Ready for a show",
    "search-value-removed": "Removed from its feed",
    "search-value-split": "A value block with payment routes",
    "search-value-image": "An image of its own",
    "search-error-unknown-value": [{"value":"field"}," cannot read ",{"value":"value"},". Use one of these values: ",{"value":"values"}],
    "search-error-one-value-only": [{"value":"field"}," takes one value, for example ",{"value":"example"}],
    "search-error-not-a-date": [{"value":"field"}," needs a date, for example ",{"value":"example"}],
    "search-error-not-a-duration": ["duration: needs a comparison or a range, for example ",{"value":"example"}],
    "search-error-excluded-scope": "in: cannot have a -. Use in:library or in:index",
    "search-error-not-a-host": "host: needs a host name with no scheme, path, port or user",
    "search-error-one-host-only": "host: takes one host only. Use -host: to exclude a host",
    "search-error-one-role-only": "role: takes one role only. Use -role: to exclude a role",
    "search-needs-word-title": "Music Index needs a word or a field to search for",
    "search-needs-word-text": "Add a word, a phrase or a field.",
    "search-library-only-title": "This search uses a Library field",
    "search-library-only-text": "Remove is:, playlist:, has: or in:library to search Music Index.",
    "search-no-results-title": "No results",
    "search-conflict-text": "The search asks for the Library and for Music Index only. Remove one of the fields.",
    "search-role-unavailable-title": "Music Index cannot search role: yet",
    "search-role-unavailable-text": "Remove the field to search Music Index.",
    "search-no-index-rows-text": "Music Index has no rows for these fields.",
    "search-cannot-run": "This search cannot run",
    "search-unsupported-text": "Remove the - from the field.",
    "search-exclusion-limit-text": "Remove a - term to search Music Index.",
    "search-exclusion-limit-title": ["Music Index takes up to ",{"number":"count"}," exclusions"],
    "search-scope-publisher-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," does not apply to artists and labels"],"other":[{"value":"tokens"}," do not apply to artists and labels"]}}],
    "search-scope-publisher-text": [{"plural":"count","fallback":"other","variants":{"one":"Remove the field to search artists and labels.","other":"Remove the fields to search artists and labels."}}],
    "search-scope-feed-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," does not apply to releases"],"other":[{"value":"tokens"}," do not apply to releases"]}}],
    "search-scope-feed-text": [{"plural":"count","fallback":"other","variants":{"one":"Remove the field to search releases.","other":"Remove the fields to search releases."}}],
    "search-scope-track-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," does not apply to tracks"],"other":[{"value":"tokens"}," do not apply to tracks"]}}],
    "search-scope-track-text": [{"plural":"count","fallback":"other","variants":{"one":"Remove the field to search tracks.","other":"Remove the fields to search tracks."}}],
    "search-scope-podcast-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," does not apply to podcasts"],"other":[{"value":"tokens"}," do not apply to podcasts"]}}],
    "search-scope-podcast-text": [{"plural":"count","fallback":"other","variants":{"one":"Remove the field to search podcasts.","other":"Remove the fields to search podcasts."}}],
    "search-unsupported-empty": "Music Index cannot apply this search yet",
    "search-unsupported-title": ["Music Index cannot exclude ",{"value":"tokens"}," yet"],
    "search-token-list": [{"value":"first"}," and ",{"value":"last"}],
    "search-saved-positive-word": ["The saved filter cannot use \"",{"value":"text"},"\". Put - before it to hide it."],
    "search-saved-library-field": ["The saved filter cannot use ",{"value":"token"}],
    "search-saved-playlist": "The saved filter cannot use kind:playlist",
    "search-saved-unsupported-exclusion": ["The saved filter cannot exclude ",{"value":"token"}],
    "search-saved-no-common-kind": "The kind: terms have no common kind",
    "search-saved-no-catalog-kind": "The kind: terms give no catalog filter",
    "search-saved-not-full-host": ["Use a full host name for ",{"value":"value"},", for example wavlake.com"],
    "search-saved-partial": ["This list does not apply ",{"value":"tokens"}," of the saved filter"],
  },
  "fr-CA": {
    "search-field-playlist-values": "un nom de liste de lecture",
    "search-field-playlist-description": "Les pistes d’une liste de lecture",
    "search-field-playlist-placeholder": "nom de la liste de lecture",
    "search-value-playlist": "Un flux de liste de lecture",
    "search-scope-podcast-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," ne s’applique pas aux balados"],"other":[{"value":"tokens"}," ne s’appliquent pas aux balados"]}}],
    "search-scope-podcast-text": [{"plural":"count","fallback":"other","variants":{"one":"Retirez le champ pour rechercher des balados.","other":"Retirez les champs pour rechercher des balados."}}],
  },
  "fr": {
    "kind-album": "Album",
    "kind-ep": "EP",
    "kind-single": "Single",
    "search-field-artist-values": "un nom d’artiste",
    "search-field-artist-description": "L’artiste de la piste ou de l’album",
    "search-field-artist-placeholder": "nom d’artiste",
    "search-field-title-values": "un titre",
    "search-field-title-description": "Le titre de la piste ou de la sortie",
    "search-field-title-placeholder": "titre de la piste",
    "search-field-release-values": "un titre de sortie",
    "search-field-release-description": "Le titre de la sortie",
    "search-field-release-placeholder": "titre de la sortie",
    "search-field-kind-description": "Le type de sortie. Séparez plusieurs types par des virgules",
    "search-field-in-description": "Rechercher uniquement dans la bibliothèque ou dans l’index",
    "search-field-date-values": "une date ou un mois",
    "search-field-after-description": "Sortie à cette date ou après",
    "search-field-before-description": "Sortie à cette date ou avant",
    "search-field-duration-description": "La durée de la piste",
    "search-field-host-values": "un nom d’hôte",
    "search-field-host-description": "L’hôte de l’URL du flux",
    "search-field-host-placeholder": "nom d’hôte",
    "search-field-role-description": "Le rôle d’un flux d’éditeur",
    "search-field-is-description": "L’état de la piste dans la bibliothèque",
    "search-field-playlist-values": "un nom de playlist",
    "search-field-playlist-description": "Les pistes d’une playlist",
    "search-field-playlist-placeholder": "nom de la playlist",
    "search-field-has-description": "Un partage de valeur ou une image qui lui est propre",
    "search-value-album": "Une sortie avec de nombreuses pistes",
    "search-value-ep": "Une sortie courte",
    "search-value-single": "Une sortie avec une seule piste",
    "search-value-playlist": "Un flux de playlist",
    "search-value-artist": "Un flux d’artiste",
    "search-value-label": "Un flux de label",
    "search-value-curator": "Un flux de curateur",
    "search-value-library": "Uniquement la bibliothèque",
    "search-value-index": "Uniquement Music Index",
    "search-value-downloaded": "Toutes les pistes sont téléchargées",
    "search-value-partial": "Certaines pistes sont téléchargées",
    "search-value-ready": "Prête pour une émission",
    "search-value-removed": "Retirée de son flux",
    "search-value-split": "Un bloc de valeur avec des destinataires de paiement",
    "search-value-image": "Une image qui lui est propre",
    "search-error-unknown-value": [{"value":"field"}," n’accepte pas la valeur ",{"value":"value"},". Utilisez l’une de ces valeurs : ",{"value":"values"}],
    "search-error-one-value-only": [{"value":"field"}," accepte une seule valeur, par exemple ",{"value":"example"}],
    "search-error-not-a-date": [{"value":"field"}," nécessite une date, par exemple ",{"value":"example"}],
    "search-error-not-a-duration": ["duration: nécessite une comparaison ou un intervalle, par exemple ",{"value":"example"}],
    "search-error-excluded-scope": "in: n’accepte pas de -. Utilisez in:library ou in:index",
    "search-error-not-a-host": "host: nécessite un nom d’hôte sans schéma, chemin, port ni nom d’utilisateur",
    "search-error-one-host-only": "host: accepte un seul hôte. Utilisez -host: pour exclure un hôte",
    "search-error-one-role-only": "role: accepte un seul rôle. Utilisez -role: pour exclure un rôle",
    "search-needs-word-title": "Music Index a besoin d’un mot ou d’un champ pour lancer la recherche",
    "search-needs-word-text": "Ajoutez un mot, une expression ou un champ.",
    "search-library-only-title": "Cette recherche utilise un champ de la bibliothèque",
    "search-library-only-text": "Retirez is:, playlist:, has: ou in:library pour rechercher dans Music Index.",
    "search-no-results-title": "Aucun résultat",
    "search-conflict-text": "La recherche comporte deux restrictions incompatibles : la bibliothèque uniquement et Music Index uniquement. Retirez l’un des champs.",
    "search-role-unavailable-title": "Music Index ne permet pas encore de rechercher avec le champ role:",
    "search-role-unavailable-text": "Retirez le champ pour rechercher dans Music Index.",
    "search-no-index-rows-text": "Music Index ne donne aucun résultat pour ces champs.",
    "search-cannot-run": "Impossible d’effectuer cette recherche",
    "search-unsupported-text": "Retirez le - du champ.",
    "search-exclusion-limit-text": "Retirez un terme avec - pour rechercher dans Music Index.",
    "search-exclusion-limit-title": ["Music Index accepte jusqu’à ",{"number":"count"}," exclusions"],
    "search-scope-publisher-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," ne s’applique pas aux artistes et aux labels"],"other":[{"value":"tokens"}," ne s’appliquent pas aux artistes et aux labels"]}}],
    "search-scope-publisher-text": [{"plural":"count","fallback":"other","variants":{"one":"Retirez le champ pour rechercher des artistes et des labels.","other":"Retirez les champs pour rechercher des artistes et des labels."}}],
    "search-scope-feed-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," ne s’applique pas aux sorties"],"other":[{"value":"tokens"}," ne s’appliquent pas aux sorties"]}}],
    "search-scope-feed-text": [{"plural":"count","fallback":"other","variants":{"one":"Retirez le champ pour rechercher des sorties.","other":"Retirez les champs pour rechercher des sorties."}}],
    "search-scope-track-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," ne s’applique pas aux pistes"],"other":[{"value":"tokens"}," ne s’appliquent pas aux pistes"]}}],
    "search-scope-track-text": [{"plural":"count","fallback":"other","variants":{"one":"Retirez le champ pour rechercher des pistes.","other":"Retirez les champs pour rechercher des pistes."}}],
    "search-scope-podcast-title": [{"plural":"count","fallback":"other","variants":{"one":[{"value":"tokens"}," ne s’applique pas aux podcasts"],"other":[{"value":"tokens"}," ne s’appliquent pas aux podcasts"]}}],
    "search-scope-podcast-text": [{"plural":"count","fallback":"other","variants":{"one":"Retirez le champ pour rechercher des podcasts.","other":"Retirez les champs pour rechercher des podcasts."}}],
    "search-unsupported-empty": "Music Index ne peut pas encore appliquer cette recherche",
    "search-unsupported-title": ["Music Index ne peut pas encore exclure ",{"value":"tokens"}],
    "search-token-list": [{"value":"first"}," et ",{"value":"last"}],
    "search-saved-positive-word": ["Le filtre enregistré ne peut pas utiliser « ",{"value":"text"}," ». Ajoutez - devant pour le masquer."],
    "search-saved-library-field": ["Le filtre enregistré ne peut pas utiliser ",{"value":"token"}],
    "search-saved-playlist": "Le filtre enregistré ne peut pas utiliser kind:playlist",
    "search-saved-unsupported-exclusion": ["Le filtre enregistré ne peut pas exclure ",{"value":"token"}],
    "search-saved-no-common-kind": "Les termes kind: n’ont aucun type en commun",
    "search-saved-no-catalog-kind": "Les termes kind: ne donnent aucun filtre de catalogue",
    "search-saved-not-full-host": ["Utilisez un nom d’hôte complet pour ",{"value":"value"},", par exemple wavlake.com"],
    "search-saved-partial": ["Cette liste n’applique pas ",{"value":"tokens"}," du filtre enregistré"],
  },
};
// END TEXTS

// The field table, in the order of HitIt ADR 0087 Decision 2 (musicindex ADR 0118
// R-QUERY-7). The crate holds the same table. `role:` shows in the field list only
// with the option `searchRoleFilter` (R-QUERY-23 item 5).
const FIELD_ROWS = [
  { token: 'artist:', value_kind: 'text', has_placeholder: true, library_only: false, fixed_values: [] },
  { token: 'title:', value_kind: 'text', has_placeholder: true, library_only: false, fixed_values: [] },
  { token: 'release:', value_kind: 'text', has_placeholder: true, library_only: false, fixed_values: [] },
  {
    token: 'kind:', value_kind: 'kind_list', values: 'album, ep, single, playlist', example: 'kind:single', library_only: false,
    fixed_values: ['album', 'ep', 'single', 'playlist'],
  },
  {
    token: 'in:', value_kind: 'scope', values: 'library, index', example: 'in:library', library_only: false,
    fixed_values: ['library', 'index'],
  },
  { token: 'after:', value_kind: 'date', example: 'after:2026-10-01', library_only: false, fixed_values: [] },
  { token: 'before:', value_kind: 'date', example: 'before:2026-10', library_only: false, fixed_values: [] },
  { token: 'duration:', value_kind: 'duration', values: '>5m, <3:30, 3m..5m', example: 'duration:3m..5m', library_only: false, fixed_values: [] },
  { token: 'host:', value_kind: 'text', has_placeholder: true, library_only: false, fixed_values: [] },
  {
    token: 'role:', value_kind: 'role', values: 'artist, label, curator', example: 'role:label', library_only: false,
    fixed_values: ['artist', 'label', 'curator'],
  },
  {
    token: 'is:', value_kind: 'library_state', values: 'downloaded, partial, ready, removed', example: 'is:downloaded', library_only: true,
    fixed_values: ['downloaded', 'partial', 'ready', 'removed'],
  },
  { token: 'playlist:', value_kind: 'text', has_placeholder: true, library_only: true, fixed_values: [] },
  {
    token: 'has:', value_kind: 'content', values: 'split, image', example: 'has:split', library_only: true,
    fixed_values: ['split', 'image'],
  },
];

// The text of a value for a query, with quotes when it needs them (musicindex ADR
// 0118 R-QUERY-11). A value with white space or a double quote gets double quotes.
// A backslash goes before each double quote and each backslash inside. Other text
// does not change. The crate has the same function.
export const quoteFieldValue = (text) => {
  let needsQuotes = false;
  let quoted = '"';
  for (const ch of text) {
    if (defaultRules.isSpace(ch) || ch === '"') needsQuotes = true;
    quoted += ch === '"' || ch === '\\' ? `\\${ch}` : ch;
  }
  return needsQuotes ? `${quoted}"` : text;
};

// The rows of the field table by the field name without its colon.
const FIELDS = Object.fromEntries(FIELD_ROWS.map((row) => [row.token.slice(0, -1), row]));

const wordsOf = (name) => FIELDS[name].fixed_values;

// The fields whose value rows are names, which the app gives. The app gives the
// host values of `host:` (musicindex ADR 0112 R-QUERY-20).
const NAME_FIELDS = ['artist', 'release', 'playlist', 'host'];

// `true` when the field list of an app shows the rows of the field `name`
// (musicindex ADR 0118 R-QUERY-7 items 3 and 6). `library` is `present` or `absent`.
// With no Library, `in:` has no row, because `in:index` alone changes nothing. With
// no option `searchRoleFilter`, `role:` has no row.
const showsField = (library, name, options = {}) => {
  if (library !== 'present' && library !== 'absent') throw new TypeError('library is "present" or "absent"');
  if (name === 'role' && options?.searchRoleFilter !== true) return false;
  if (library === 'present') return true;
  return !FIELDS[name].library_only && name !== 'in';
};

const note = (title, text) => ({ title, text });

// The count rule: the track counts that give each kind when the feed states no
// kind (musicindex ADR 0049 R-QUERY-6). Null means that no count gives the kind,
// so `kind:` sends no Index request for it. The label and the request both read
// this table, and a test of EP settings changes this table only.
const TRACK_COUNTS = {
  album: { min: 2, max: null },
  ep: null,
  single: { min: 1, max: 1 },
};

// The value of `kind` that finds a feed with no stated kind (Stophammer ADR 0085
// section 6).
const UNSTATED_KIND = 'unknown';

const inCounts = (counts, count) => counts !== null
  && count >= counts.min
  && (counts.max === null || count <= counts.max);

// The Index parameters of the `kind:` values `kinds`, or null when the values send
// no Index request. `playlist` gives no parameter here, because the plan gives it
// `medium` (musicindex ADR 0118 R-QUERY-22). The result holds each track count from
// the lowest limit to the highest limit, so the count rule must give a range with no
// gap for each set of values.
export const kindPairs = (kinds) => {
  const ranges = kinds.map((kind) => TRACK_COUNTS[kind] ?? null).filter((counts) => counts !== null);
  if (ranges.length === 0) return null;
  const min = Math.min(...ranges.map((counts) => counts.min));
  const max = ranges.some((counts) => counts.max === null)
    ? null
    : Math.max(...ranges.map((counts) => counts.max));
  const pairs = [['kind', UNSTATED_KIND]];
  if (max === min) {
    pairs.push(['tracks', String(min)]);
  } else {
    pairs.push(['min_tracks', String(min)]);
    if (max !== null) pairs.push(['max_tracks', String(max)]);
  }
  return pairs;
};

// The `sort` and `reverse` parameters of one search (Stophammer ADR 0084).
//
// `order` is { sort, reverse }, with the sort `relevance`, `name` or `date`. `run`
// is `live` or `command`. `capabilities` is the list `capabilities` of
// GET /v1/node/capabilities. A node that does not list `sort` gets no parameter
// (section 11). A live search keeps `relevance` (Consequences). `relevance` gets no
// parameter, because a request with no word gives 400 for `sort=relevance` (section
// 5), and the default of the node is the same sequence (section 4). A cursor
// continues only the sequence that gave it (section 9), so the website keeps one
// order for all pages of a run.
export const indexOrderPairs = (order, run, capabilities) => {
  if (!capabilities.includes('sort') || run === 'live') return [];
  if (order.sort !== 'name' && order.sort !== 'date') return [];
  const pairs = [['sort', order.sort]];
  if (order.reverse === true) pairs.push(['reverse', 'true']);
  return pairs;
};

// The host in ASCII lowercase, with no trailing dot.
const hostKey = (host) => defaultRules.lowerAscii(host.endsWith('.') ? host.slice(0, -1) : host);

// `true` when `feedHost` is the host of `value` or a subdomain of it (musicindex ADR
// 0062 R-QUERY-16 item 2, Stophammer ADR 0080 section 5). ASCII letters fold, and
// one trailing dot on each side has no effect. Other letters do not fold. An empty
// value or an empty feed host matches nothing. The app gives the host of the feed
// URL, and this function parses no URL. The crate has the same function.
export const hostMatches = (value, feedHost) => {
  const key = hostKey(value);
  const feed = hostKey(feedHost);
  if (key === '' || feed === '') return false;
  return feed === key || (feed.endsWith(key) && feed[feed.length - key.length - 1] === '.');
};

// `true` when a Library row stays for one `host:` term (musicindex ADR 0062
// R-QUERY-16 item 3). `excluded` is `true` for `-host:`. `feedHost` is the host of
// the feed URL of the row, or null when the row has no such host. A row with no
// host does not match `host:`, and `-host:` does not remove it.
export const hostKeepsRow = (value, excluded, feedHost) => (feedHost === null
  ? excluded
  : hostMatches(value, feedHost) !== excluded);

// The example queries, in the order that each app shows them (musicindex ADR 0118
// R-QUERY-21 item 9). An example names no artist, no release, no track and no
// playlist (item 6). The review of each change of the list does that check. The
// crate holds the same list.
export const exampleQueryList = Object.freeze([
  'kind:single after:2026-01-01',
  'kind:album -host:wavlake.com',
  'duration:3m..5m -title:remix',
  'kind:playlist songs',
  'role:label',
]);

const pad = (number, width) => String(number).padStart(width, '0');
const dayText = (year, month, day) => `${pad(year, 4)}-${pad(month, 2)}-${pad(day, 2)}`;

function messageFormatter(language, texts) {
  let locale;
  try {
    locale = new Intl.Locale(language?.replaceAll('_', '-') ?? 'en');
  } catch {
    locale = new Intl.Locale('en');
  }
  const tags = [...new Set([locale.baseName, locale.language, 'en'])].filter(
    (candidate) => Object.hasOwn(texts, candidate) && Object.keys(texts[candidate]).length > 0,
  );
  const localeHasText = tags.includes(locale.baseName) || tags.includes(locale.language);
  const numbers = new Intl.NumberFormat(localeHasText ? locale : 'en');
  const plurals = Object.fromEntries(tags.map((candidate) => [candidate, new Intl.PluralRules(candidate)]));

  const render = (pattern, args, pluralRules) => {
    if (typeof pattern === 'string') return pattern;
    return pattern.map((part) => {
      if (typeof part === 'string') return part;
      if ('value' in part) return args[part.value];
      if ('number' in part) return numbers.format(args[part.number]);
      const category = pluralRules.select(args[part.plural]);
      return render(part.variants[category] ?? part.variants[part.fallback], args, pluralRules);
    }).join('');
  };
  return (key, args = {}) => {
    const source = tags.find((candidate) => Object.hasOwn(texts[candidate], key));
    if (source === undefined) throw new Error(`Add the message ${key} to the English catalog.`);
    return render(texts[source][key], args, plurals[source]);
  };
}

export function createQueryText({ language, texts = TEXTS, ...overrides } = {}) {
  const rules = { ...defaultRules, ...overrides };
  const message = messageFormatter(language, texts);
  const fieldTable = Object.freeze(FIELD_ROWS.map((row) => {
    const { token, value_kind, library_only } = row;
    const name = token.slice(0, -1);
    const valueName = value_kind === 'date' ? 'date' : name;
    const placeholder = row.has_placeholder ? message(`search-field-${name}-placeholder`) : null;
    const fixedValues = row.fixed_values.map((word) => Object.freeze({
      word,
      description: message(`search-value-${word}`),
    }));
    return Object.freeze({
      token,
      value_kind,
      values: row.values ?? message(`search-field-${valueName}-values`),
      example: placeholder === null ? row.example : token + quoteFieldValue(placeholder),
      placeholder,
      description: message(`search-field-${name}-description`),
      library_only,
      fixed_values: Object.freeze(fixedValues),
    });
  }));
  const fieldViews = Object.fromEntries(fieldTable.map((row) => [row.token.slice(0, -1), row]));
  const kindLabel = (kind) => ['album', 'ep', 'single'].includes(kind) ? message(`kind-${kind}`) : undefined;

  // Joins the tokens with the list message.
  const tokenList = (tokens) => (tokens.length < 2
    ? tokens.join('')
    : message('search-token-list', { first: tokens.slice(0, -1).join(', '), last: tokens.at(-1) }));
  const needsAWord = () => note(message('search-needs-word-title'), message('search-needs-word-text'));

  const fieldError = (code, args) => ({
    code,
    get message() {
      const name = args?.field?.slice(0, -1);
      return message(`search-error-${code.replaceAll('_', '-')}`, {
        values: fieldViews[name]?.values,
        example: fieldViews[name]?.example,
        ...args,
      });
    },
  });

  const trim = (text) => {
    let start = 0;
    let end = text.length;
    while (start < end && rules.isSpace(text[start])) start += 1;
    while (end > start && rules.isSpace(text[end - 1])) end -= 1;
    return text.slice(start, end);
  };

  const fieldOf = (name) => {
    const lower = rules.lowerAscii(name);
    return Object.hasOwn(FIELDS, lower) ? lower : null;
  };

  const hasValuePrefix = (name, prefix) => {
    const lower = prefix.toLowerCase();
    return wordsOf(name).some((word) => word.startsWith(lower));
  };

  const readQuoted = (text, quoteAt) => {
    let content = '';
    let at = quoteAt + 1;
    while (at < text.length) {
      const ch = text[at];
      if (ch === '"') return { content, end: at + 1 };
      if (ch === '\\') {
        const next = text[at + 1];
        if (next === '"' || next === '\\') {
          content += next;
          at += 2;
        } else if (next === undefined) {
          content += '\\';
          at += 1;
        } else {
          content += `\\${next}`;
          at += 2;
        }
        continue;
      }
      content += ch;
      at += 1;
    }
    return { content, end: text.length };
  };

  const readDate = (value) => {
    if (!/^[\x00-\x7F]*$/.test(value) || value[4] !== '-') return null;
    const year = rules.readNumber(value.slice(0, 4));
    if (year === null) return null;
    const y = Number(year);
    if (value.length === 10 && value[7] === '-') {
      const month = rules.readNumber(value.slice(5, 7));
      const day = rules.readNumber(value.slice(8, 10));
      if (month === null || day === null) return null;
      if (!rules.validDay(y, Number(month), Number(day))) return null;
      const text = dayText(y, Number(month), Number(day));
      return { first_day: text, last_day: text };
    }
    if (value.length === 7) {
      const month = rules.readNumber(value.slice(5, 7));
      if (month === null || !rules.validDay(y, Number(month), 1)) return null;
      let last = 31;
      while (!rules.validDay(y, Number(month), last)) last -= 1;
      return { first_day: dayText(y, Number(month), 1), last_day: dayText(y, Number(month), last) };
    }
    return null;
  };

  const checked = (value) => (value <= U64_MAX ? value : null);

  const readSexagesimal = (text) => {
    if (text.length !== 2) return null;
    const value = rules.readNumber(text);
    return value !== null && value < 60n ? value : null;
  };

  const readClock = (text) => {
    const parts = text.split(':');
    if (parts.length === 2) {
      const minutes = rules.readNumber(parts[0]);
      const seconds = readSexagesimal(parts[1]);
      if (minutes === null || seconds === null) return null;
      const scaled = checked(minutes * 60n);
      return scaled === null ? null : checked(scaled + seconds);
    }
    if (parts.length === 3) {
      const hours = rules.readNumber(parts[0]);
      const minutes = readSexagesimal(parts[1]);
      const seconds = readSexagesimal(parts[2]);
      if (hours === null || minutes === null || seconds === null) return null;
      const scaled = checked(hours * 3600n);
      if (scaled === null) return null;
      const withMinutes = checked(scaled + minutes * 60n);
      return withMinutes === null ? null : checked(withMinutes + seconds);
    }
    return null;
  };

  const readUnits = (text) => {
    if (text === '') return null;
    const factors = { h: [1, 3600n], m: [2, 60n], s: [3, 1n] };
    let total = 0n;
    let lastRank = 0;
    let rest = text;
    while (rest !== '') {
      const digits = /^[0-9]*/.exec(rest)[0];
      const amount = rules.readNumber(digits);
      if (amount === null) return null;
      const unit = rest[digits.length];
      if (unit === undefined) return null;
      const entry = factors[rules.lowerAscii(unit)];
      if (entry === undefined || !Object.hasOwn(factors, rules.lowerAscii(unit))) return null;
      const [rank, factor] = entry;
      if (rank <= lastRank) return null;
      lastRank = rank;
      const scaled = checked(amount * factor);
      if (scaled === null) return null;
      total = checked(total + scaled);
      if (total === null) return null;
      rest = rest.slice(digits.length + 1);
    }
    return total;
  };

  const readAmount = (text) => {
    const secs = text.includes(':') ? readClock(text) : readUnits(text);
    return secs !== null && secs <= U32_MAX ? secs : null;
  };

  const readDuration = (value) => {
    const range = value.indexOf('..');
    if (range >= 0) {
      const min = readAmount(value.slice(0, range));
      const max = readAmount(value.slice(range + 2));
      if (min === null || max === null || min > max) return null;
      return { min_secs: Number(min), max_secs: Number(max) };
    }
    if (value.startsWith('>=')) {
      const min = readAmount(value.slice(2));
      return min === null ? null : { min_secs: Number(min), max_secs: null };
    }
    if (value.startsWith('>')) {
      const min = readAmount(value.slice(1));
      if (min === null || min === U32_MAX) return null;
      return { min_secs: Number(min) + 1, max_secs: null };
    }
    if (value.startsWith('<=')) {
      const max = readAmount(value.slice(2));
      return max === null ? null : { min_secs: null, max_secs: Number(max) };
    }
    if (value.startsWith('<')) {
      const max = readAmount(value.slice(1));
      if (max === null || max === 0n) return null;
      return { min_secs: null, max_secs: Number(max) - 1 };
    }
    return null;
  };

  const unknownValue = (name, value) => fieldError('unknown_value', {
    field: FIELDS[name].token,
    value,
  });

  const kindsState = (value) => {
    const items = value.split(',').map(trim).filter((item) => item !== '');
    const kinds = [];
    for (const [index, item] of items.entries()) {
      const kind = wordsOf('kind').find((word) => rules.lowerAscii(item) === word);
      if (kind === undefined) {
        if (index + 1 === items.length && hasValuePrefix('kind', item)) break;
        return { state: 'invalid', error: unknownValue('kind', item) };
      }
      if (!kinds.includes(kind)) kinds.push(kind);
    }
    return kinds.length === 0 ? { state: 'incomplete' } : { state: 'valid', value: { kinds } };
  };

  const oneValueState = (name, value, key) => {
    if (value.includes(',')) {
      return {
        state: 'invalid',
        error: fieldError('one_value_only', { field: FIELDS[name].token }),
      };
    }
    const trimmed = trim(value);
    const word = wordsOf(name).find((candidate) => rules.lowerAscii(trimmed) === candidate);
    if (word !== undefined) return { state: 'valid', value: { [key]: word } };
    if (hasValuePrefix(name, trimmed)) return { state: 'incomplete' };
    return { state: 'invalid', error: unknownValue(name, value) };
  };

  // `true` when `value` has no white space, `/`, `\`, `?`, `#`, `@` or `,`, and no
  // `:` that is not in square brackets (musicindex ADR 0062 R-QUERY-14). Stophammer does
  // each other check.
  const isHostValue = (value) => {
    let inBrackets = false;
    for (const ch of value) {
      if (ch === '[') inBrackets = true;
      else if (ch === ']') inBrackets = false;
      else if (ch === ':' ? !inBrackets : '/\\?#@,'.includes(ch) || rules.isSpace(ch)) return false;
    }
    return true;
  };

  // A second correct `host:` term with no `-` is a field error, because Stophammer
  // refuses a second `host` value (musicindex ADR 0062 R-QUERY-13 item 4). A second
  // `role:` term is the same (Stophammer ADR 0124 section 3). `seen` records a
  // correct term of each field in the text before this one.
  const ONE_VALUE_ERRORS = {
    host: fieldError('one_host_only'),
    role: fieldError('one_role_only'),
  };
  const hostRule = (seen, name, excluded, state) => {
    if (!(name in ONE_VALUE_ERRORS) || excluded || state.state !== 'valid') return state;
    if (seen[name]) return { state: 'invalid', error: ONE_VALUE_ERRORS[name] };
    seen[name] = true;
    return state;
  };

  const exampleValue = (name) => FIELDS[name].example.slice(name.length + 1);

  const valueState = (name, value, excluded) => {
    if (trim(value) === '') return { state: 'incomplete' };
    if (name === 'host') {
      return isHostValue(value)
        ? { state: 'valid', value: { text: value } }
        : { state: 'invalid', error: fieldError('not_a_host') };
    }
    switch (FIELDS[name].value_kind) {
      case 'text':
        return { state: 'valid', value: { text: value } };
      case 'kind_list':
        return kindsState(value);
      case 'scope':
        if (excluded) {
          return {
            state: 'invalid',
            error: fieldError('excluded_scope'),
          };
        }
        return oneValueState(name, value, 'scope');
      case 'date': {
        const date = readDate(value);
        return date === null
          ? { state: 'invalid', error: fieldError('not_a_date', { field: FIELDS[name].token, example: exampleValue(name) }) }
          : { state: 'valid', value: date };
      }
      case 'duration': {
        const range = readDuration(value);
        return range === null
          ? { state: 'invalid', error: fieldError('not_a_duration', { example: exampleValue('duration') }) }
          : { state: 'valid', value: range };
      }
      case 'library_state':
        return oneValueState(name, value, 'state');
      case 'role':
        return oneValueState(name, value, 'role');
      default:
        return oneValueState(name, value, 'content');
    }
  };

  const fieldTerm = (seen, raw, excluded, name, value) => {
    const checked = hostRule(seen, name, excluded, valueState(name, value, excluded));
    const { state, value: typed = null, error = null } = checked;
    return { raw, excluded, kind: 'field', field: `${name}:`, state, value: typed, error };
  };

  const parse = (text) => {
    const terms = [];
    const seen = { host: false };
    let pos = 0;
    while (pos < text.length) {
      if (rules.isSpace(text[pos])) {
        pos += 1;
        continue;
      }
      const excluded = text[pos] === '-';
      const start = excluded ? pos + 1 : pos;
      if (start >= text.length || rules.isSpace(text[start])) {
        pos = start;
        continue;
      }
      if (text[start] === '"') {
        const quoted = readQuoted(text, start);
        if (quoted.content !== '') {
          terms.push({ raw: text.slice(pos, quoted.end), excluded, kind: 'phrase', text: quoted.content });
        }
        pos = quoted.end;
        continue;
      }
      let wordEnd = start;
      while (wordEnd < text.length && !rules.isSpace(text[wordEnd])) wordEnd += 1;
      const word = text.slice(start, wordEnd);
      const colon = word.indexOf(':');
      const name = colon >= 0 ? fieldOf(word.slice(0, colon)) : null;
      if (name !== null) {
        const valueStart = start + colon + 1;
        if (text[valueStart] === '"') {
          const quoted = readQuoted(text, valueStart);
          terms.push(fieldTerm(seen, text.slice(pos, quoted.end), excluded, name, quoted.content));
          pos = quoted.end;
        } else {
          terms.push(fieldTerm(seen, text.slice(pos, wordEnd), excluded, name, text.slice(valueStart, wordEnd)));
          pos = wordEnd;
        }
        continue;
      }
      terms.push({ raw: text.slice(pos, wordEnd), excluded, kind: 'word', text: word });
      pos = wordEnd;
    }
    return terms;
  };

  const validFields = (terms) => terms.filter((term) => term.kind === 'field' && term.state === 'valid');
  const fieldName = (term) => term.field.slice(0, -1);

  const scope = (terms) => {
    let libraryField = false;
    let inLibrary = false;
    let inIndex = false;
    for (const term of validFields(terms)) {
      if (FIELDS[fieldName(term)].library_only) libraryField = true;
      if (term.value.scope === 'library') inLibrary = true;
      if (term.value.scope === 'index') inIndex = true;
    }
    if (inIndex && (libraryField || inLibrary)) return 'conflict';
    if (inIndex) return 'index_only';
    return libraryField || inLibrary ? 'library_only' : 'everything';
  };

  // A space for each quote and each backslash (musicindex ADR 0049 R-QUERY-5).
  const withSpaces = (text) => text.replace(/["\\]/g, ' ');

  // A word that has two parts after withSpaces gives two words. Null means that
  // no part remains.
  const indexWord = (word) => {
    const parts = [];
    let part = '';
    for (const ch of withSpaces(word)) {
      if (rules.isSpace(ch)) {
        if (part !== '') parts.push(part);
        part = '';
      } else {
        part += ch;
      }
    }
    if (part !== '') parts.push(part);
    return parts.length === 0 ? null : parts.join(' ');
  };

  // The text of withSpaces in double quotes. Null means that the phrase has no text.
  const indexPhrase = (phrase) => {
    const spaced = withSpaces(phrase);
    return trim(spaced) === '' ? null : `"${spaced}"`;
  };

  const indexTerm = (term) => (term.kind === 'word' ? indexWord(term.text) : indexPhrase(term.text));

  // A term holds no offset, so the raw text tells if a field value has double quotes.
  const valueIsQuoted = (term) => term.raw[term.raw.indexOf(':') + 1] === '"';

  // A value in double quotes with a white space, a quote or a backslash is a
  // phrase. Each other value follows the rule of a word.
  const indexText = (term) => {
    const { text } = term.value;
    return valueIsQuoted(term) && [...text].some((ch) => rules.isSpace(ch) || ch === '"' || ch === '\\')
      ? indexPhrase(text)
      : indexWord(text);
  };

  const indexQ = (terms) => {
    const words = terms.filter((term) => !term.excluded && term.kind !== 'field');
    // A text with no word that can run gives no q (musicindex ADR 0118 R-QUERY-8).
    if (!words.some((term) => rules.isAlphanumeric(term.text))) return null;
    const parts = words
      .map(indexTerm)
      .filter((part) => part !== null);
    return parts.length === 0 ? null : parts.join(' ');
  };

  // The kind of a release (musicindex ADR 0020 R-WORD-1). `stated` is the value that
  // the feed states. It wins when it names a kind. Without a stated value, the count
  // rule decides. A count that no kind holds, such as zero, gives `album`.
  const releaseKind = (stated, trackCount) => {
    if (stated !== null && stated !== undefined) {
      const word = rules.lowerAscii(trim(stated));
      if (Object.hasOwn(TRACK_COUNTS, word)) return word;
    }
    return ['single', 'ep', 'album'].find((kind) => inCounts(TRACK_COUNTS[kind], trackCount)) ?? 'album';
  };

  // The fields that the Index can apply with `-` (musicindex ADR 0112 R-QUERY-18 item 1,
  // Stophammer ADR 0124 section 3). The plan sends `role:` only with `searchRoleFilter`.
  const INDEX_EXCLUSIONS = ['artist:', 'title:', 'release:', 'host:', 'role:'];

  // `options.sendExclusionsOnly` is `true` when the node runs a request with only
  // `not_` parameters (musicindex ADR 0112 R-QUERY-18). Then an excluded word,
  // phrase or field that the Index can apply also counts.
  const sendsExclusionsOnly = (options) => options?.sendExclusionsOnly === true;

  // `options.searchMedium` is `true` when the node states the capability
  // `search_medium`. Then the feed request also finds the playlists with
  // `medium=music,musicL` (Stophammer ADR 0100 item 9). A track or publisher
  // request gets no `medium`, because the node gives 400 for it. With no option,
  // `kind:playlist` sends no request (musicindex ADR 0118 R-QUERY-22 item 3).
  const searchesMedium = (options) => options?.searchMedium === true;

  // `options.searchRoleFilter` is `true` when the node states the capability
  // `search_role_filter` (musicindex ADR 0118 R-QUERY-23 item 5, Stophammer ADR 0124
  // section 5). Then the field list shows `role:`, and only the publisher request gets
  // `role` and `not_role`. With no option, a plan with `role:` gives the skip
  // `role_unavailable`.
  const searchesRoleFilter = (options) => options?.searchRoleFilter === true;
  // The most `not_` parameters that the node takes in one request (Stophammer
  // ADR 0100 section "The Filters"). The crate holds the same value.
  const INDEX_EXCLUSION_MAX = 10;

  const runnable = (terms, options = {}) => terms
    .filter((term) => !term.excluded
      || (sendsExclusionsOnly(options) && (term.kind !== 'field' || INDEX_EXCLUSIONS.includes(term.field))))
    .some((term) => (term.kind === 'field'
      ? term.state === 'valid' && term.field !== 'in:'
      : rules.isAlphanumeric(term.text)));

  const emptyFilters = () => ({
    artist: null,
    title: null,
    release: null,
    kinds: [],
    after: null,
    before: null,
    min_duration: null,
    max_duration: null,
    host: null,
    not_artist: [],
    not_title: [],
    not_release: [],
    not_host: [],
    not_q: [],
    // The `role` and the `not_role` values (Stophammer ADR 0124 section 3). Only a
    // publisher request takes them.
    role: null,
    not_role: [],
    // The `medium` of the feed request: null, `music,musicL` or `musicL`
    // (Stophammer ADR 0100 item 9).
    medium: null,
  });

  // Returns null when the kind: terms share no kind, or when their kinds send no
  // Index request. A set of kinds with `playlist` stays, and mediumOf decides it.
  const filtersOf = (terms) => {
    const filters = emptyFilters();
    for (const term of terms) {
      if (term.kind !== 'field') {
        // An excluded term with no alphanumeric character cannot run.
        const text = term.excluded && rules.isAlphanumeric(term.text) ? indexTerm(term) : null;
        if (text !== null) filters.not_q.push(text);
        continue;
      }
      if (term.state !== 'valid') continue;
      const name = fieldName(term);
      if (name === 'artist' || name === 'title' || name === 'release') {
        const text = indexText(term);
        if (text === null) continue;
        if (term.excluded) filters[`not_${name}`].push(text);
        else filters[name] = filters[name] === null ? text : `${filters[name]} ${text}`;
      } else if (name === 'host') {
        // The value goes as the person typed it. The parser gives one correct
        // `host:` term with no `-` at most.
        if (term.excluded) filters.not_host.push(term.value.text);
        else filters.host = term.value.text;
      } else if (name === 'role') {
        // The parser gives one correct positive `role:` term at most.
        if (term.excluded) filters.not_role.push(term.value.role);
        else filters.role = term.value.role;
      } else if (term.excluded) {
        continue;
      } else if (name === 'kind') {
        filters.kinds = filters.kinds.length === 0
          ? [...term.value.kinds]
          : filters.kinds.filter((kind) => term.value.kinds.includes(kind));
        if (filters.kinds.length === 0) return null;
      } else if (name === 'after') {
        if (filters.after === null || term.value.first_day > filters.after) filters.after = term.value.first_day;
      } else if (name === 'before') {
        if (filters.before === null || term.value.last_day < filters.before) filters.before = term.value.last_day;
      } else if (name === 'duration') {
        const { min_secs: min, max_secs: max } = term.value;
        if (min !== null) filters.min_duration = filters.min_duration === null ? min : Math.max(filters.min_duration, min);
        if (max !== null) filters.max_duration = filters.max_duration === null ? max : Math.min(filters.max_duration, max);
      }
    }
    if (filters.kinds.length > 0 && !filters.kinds.includes('playlist') && kindPairs(filters.kinds) === null) return null;
    return filters;
  };

  // The `medium` of the feed request for the kinds of `filters`, or undefined when
  // no request gives the kinds (musicindex ADR 0118 R-QUERY-22). It removes
  // `playlist` from the kinds. With no option `searchMedium`, the node cannot find a
  // playlist. A playlist has no track, so the track count of a release kind removes
  // each playlist, and one request cannot give the playlists and a release kind with
  // a request (item 4). `ep` has no request, so `kind:ep,playlist` gives the
  // playlists.
  const mediumOf = (filters, options) => {
    if (!filters.kinds.includes('playlist')) return searchesMedium(options) ? 'music,musicL' : null;
    filters.kinds = filters.kinds.filter((kind) => kind !== 'playlist');
    if (!searchesMedium(options) || kindPairs(filters.kinds) !== null) return undefined;
    filters.kinds = [];
    return 'musicL';
  };

  // `true` when `kind:playlist` with `searchMedium` gives `medium=musicL`, and the
  // terms have no word and no positive filter. The node gives
  // `missing_positive_term` for such a request, because `medium` is not a positive
  // term (Stophammer ADR 0123 section 1). The plan gives a skip, and the query needs
  // a word.
  const playlistsNeedAWord = (terms, options) => {
    const filters = filtersOf(terms);
    if (filters === null) return false;
    return mediumOf(filters, options) === 'musicL' && indexQ(terms) === null && !hasPositive(filters);
  };

  // `true` when the filters find only the playlists, before or after mediumOf.
  const playlistsOnly = (filters) => filters.medium === 'musicL' || filters.kinds.includes('playlist');

  const hasDuration = (filters) => filters.min_duration !== null || filters.max_duration !== null;

  const hasPositive = (filters) => filters.artist !== null
    || filters.title !== null
    || filters.release !== null
    || filters.kinds.length > 0
    || filters.after !== null
    || filters.before !== null
    || hasDuration(filters)
    || filters.host !== null
    || filters.role !== null;

  const hasExclusion = (filters) => filters.not_artist.length > 0
    || filters.not_title.length > 0
    || filters.not_release.length > 0
    || filters.not_host.length > 0
    || filters.not_q.length > 0
    || filters.not_role.length > 0;

  const pairsOf = (filters) => {
    const pairs = [];
    for (const name of ['artist', 'title', 'release', 'host']) {
      if (filters[name] !== null) pairs.push([name, filters[name]]);
    }
    for (const name of ['not_artist', 'not_title', 'not_release', 'not_host', 'not_q']) {
      for (const value of filters[name]) pairs.push([name, value]);
    }
    if (filters.role !== null) pairs.push(['role', filters.role]);
    for (const role of filters.not_role) pairs.push(['not_role', role]);
    pairs.push(...(kindPairs(filters.kinds) ?? []));
    if (filters.after !== null) pairs.push(['after', filters.after]);
    if (filters.before !== null) pairs.push(['before', filters.before]);
    if (filters.min_duration !== null) pairs.push(['min_duration', String(filters.min_duration)]);
    if (filters.max_duration !== null) pairs.push(['max_duration', String(filters.max_duration)]);
    if (filters.medium !== null) pairs.push(['medium', filters.medium]);
    return pairs;
  };

  // When the request of a type has no parameter, the type sends no request
  // (musicindex ADR 0112 R-QUERY-18 item 5). `medium=music,musicL` is not a positive
  // term, so it does not change whether a request is sent.
  const requestOf = (q, filters) => {
    if (q === null && !hasPositive(filters) && !hasExclusion(filters)) return null;
    return { q, params: pairsOf(filters) };
  };

  // `true` when `entity` does not take a positive filter of these filters. A track
  // and a publisher refuse `kind:playlist` (musicindex ADR 0118 R-QUERY-22 item 2).
  const refusedBy = (entity, filters) => {
    // Only a publisher takes `role` (Stophammer ADR 0124 section 3).
    if (entity === 'feed') return hasDuration(filters) || filters.role !== null;
    if (entity === 'track') return playlistsOnly(filters) || filters.role !== null;
    if (entity === 'publisher') {
      return filters.release !== null
        || filters.kinds.length > 0
        || playlistsOnly(filters)
        || filters.after !== null
        || filters.before !== null
        || hasDuration(filters);
    }
    return false;
  };

  // The plan of the terms. With `options.sendExclusionsOnly`, a text with only
  // exclusions sends its `not_` parameters and no `q` (musicindex ADR 0112
  // R-QUERY-18). With no option, it gives the skip `exclusions_only`.
  const plan = (terms, options = {}) => {
    const queryScope = scope(terms);
    if (queryScope === 'conflict' || queryScope === 'library_only') return { skip: queryScope };
    if (!searchesRoleFilter(options) && validFields(terms).some((term) => term.field === 'role:')) {
      return { skip: 'role_unavailable' };
    }
    const tokens = [];
    for (const term of validFields(terms)) {
      if (term.excluded && ['kind:', 'after:', 'before:', 'duration:'].includes(term.field) && !tokens.includes(term.field)) {
        tokens.push(term.field);
      }
    }
    if (tokens.length > 0) return { skip: 'unsupported', tokens };
    const filters = filtersOf(terms);
    if (filters === null) return { skip: 'no_index_part' };
    const medium = mediumOf(filters, options);
    if (medium === undefined) return { skip: 'no_index_part' };
    filters.medium = medium;
    const q = indexQ(terms);
    if (q === null && !hasPositive(filters) && !(sendsExclusionsOnly(options) && hasExclusion(filters))) {
      return { skip: hasExclusion(filters) ? 'exclusions_only' : 'no_index_part' };
    }
    // The node gives 400 for `medium` with a track or publisher request, and for
    // `not_role` with a feed or track request. A feed or a track has no role, so no
    // row of them has the excluded role.
    const other = { ...filters, medium: null };
    const requests = {
      feed: refusedBy('feed', filters) ? null : requestOf(q, { ...filters, not_role: [] }),
      track: refusedBy('track', filters) ? null : requestOf(q, { ...other, not_role: [] }),
      publisher: refusedBy('publisher', filters) ? null : requestOf(q, { ...other, not_release: [] }),
    };
    // A request that no entity takes sends nothing, for example
    // `kind:playlist duration:>5m`.
    if (Object.values(requests).every((request) => request === null)) return { skip: 'no_index_part' };
    // The node gives 400 for the 11th exclusion of one request (Stophammer ADR
    // 0100 section "The Filters" and ADR 0124 section 3).
    const exclusionCount = (request) => request.params.filter(([name]) => name.startsWith('not_')).length;
    if (Object.values(requests).some((request) => request !== null && exclusionCount(request) > INDEX_EXCLUSION_MAX)) {
      return { skip: 'too_many_exclusions' };
    }
    return requests;
  };

  // The raw terms of the text, with the UTF-16 offsets that the cursor needs. This
  // is the lexer of the crate, so each offset agrees with its byte offset.
  const rawTerms = (text) => {
    const terms = [];
    let pos = 0;
    while (pos < text.length) {
      if (rules.isSpace(text[pos])) {
        pos += 1;
        continue;
      }
      const excluded = text[pos] === '-';
      const bodyStart = excluded ? pos + 1 : pos;
      const term = { start: pos, bodyStart, excluded };
      if (bodyStart >= text.length || rules.isSpace(text[bodyStart])) {
        terms.push({ ...term, end: bodyStart, shape: 'empty' });
        pos = bodyStart;
        continue;
      }
      if (text[bodyStart] === '"') {
        const quoted = readQuoted(text, bodyStart);
        terms.push({ ...term, end: quoted.end, shape: 'phrase' });
        pos = quoted.end;
        continue;
      }
      let wordEnd = bodyStart;
      while (wordEnd < text.length && !rules.isSpace(text[wordEnd])) wordEnd += 1;
      const word = text.slice(bodyStart, wordEnd);
      const colon = word.indexOf(':');
      const name = colon >= 0 ? fieldOf(word.slice(0, colon)) : null;
      if (name === null) {
        terms.push({ ...term, end: wordEnd, shape: 'word', word });
        pos = wordEnd;
        continue;
      }
      const colonAt = bodyStart + colon;
      const valueStart = colonAt + 1;
      const quoted = text[valueStart] === '"';
      const read = quoted ? readQuoted(text, valueStart) : null;
      const end = quoted ? read.end : wordEnd;
      const value = quoted ? read.content : text.slice(valueStart, wordEnd);
      terms.push({ ...term, end, shape: 'field', name, colon: colonAt, valueStart, quoted, value });
      pos = end;
    }
    return terms;
  };

  // The text of a value prefix that a person types. A quote at the start opens the
  // value, and the escapes after it read as in the parser.
  const unquoteValuePrefix = (prefix) => {
    if (!prefix.startsWith('"')) return prefix;
    let out = '';
    let at = 1;
    while (at < prefix.length) {
      const ch = prefix[at];
      if (ch === '"') break;
      if (ch === '\\') {
        const next = prefix[at + 1];
        if (next === '"' || next === '\\') out += next;
        else if (next === undefined) out += '\\';
        else out += `\\${next}`;
        at += 2;
        continue;
      }
      out += ch;
      at += 1;
    }
    return out;
  };

  // The term under the cursor. `cursor` counts UTF-16 code units. A cursor in a
  // surrogate pair moves back to the start of the pair.
  const cursorTerm = (text, at) => {
    let cursor = Math.max(0, Math.min(at, text.length));
    if (cursor > 0 && cursor < text.length && /[\uD800-\uDBFF]/.test(text[cursor - 1]) && /[\uDC00-\uDFFF]/.test(text[cursor])) {
      cursor -= 1;
    }
    const raw = rawTerms(text).find((term) => term.start <= cursor && cursor <= term.end);
    if (raw === undefined) return { cursor, raw: null, range: [cursor, cursor], partial: { kind: 'name', prefix: '' } };
    const typedEnd = Math.max(cursor, raw.bodyStart);
    const named = (end) => ({ kind: 'name', prefix: text.slice(raw.bodyStart, end) });
    let partial;
    if (raw.shape === 'empty') partial = { kind: 'name', prefix: '' };
    else if (raw.shape === 'phrase') partial = { kind: 'other' };
    else if (raw.shape === 'word') partial = raw.word.includes(':') ? { kind: 'other' } : named(typedEnd);
    else if (typedEnd <= raw.colon) partial = named(typedEnd);
    else {
      const typed = Math.min(Math.max(typedEnd, raw.valueStart), raw.end);
      let start = raw.valueStart;
      let end = raw.end;
      // A quoted value is one item. Its commas do not split it.
      if (raw.name === 'kind' && !raw.quoted) {
        start = raw.valueStart + text.slice(raw.valueStart, typed).lastIndexOf(',') + 1;
        const comma = text.slice(typed, raw.end).indexOf(',');
        end = comma < 0 ? raw.end : typed + comma;
      }
      partial = { kind: 'value', name: raw.name, prefix: text.slice(start, typed), range: [start, end] };
    }
    return { cursor, raw, range: [raw.bodyStart, raw.end], partial };
  };

  // The rows of the field list for `text` and the UTF-16 offset `cursor` (musicindex
  // ADR 0118 R-QUERY-7 item 2). `library` is `present` or `absent`. `options` are the
  // options of the plan, and `role:` has rows only with `searchRoleFilter`. An empty field
  // name prefix gives no field row. The result has
  // `edit`, the range that a row replaces, or null. It has `rows`, each a field
  // token or a field token with a value word. It has `names`, the field and the
  // typed prefix of the name rows that the app gives, or null. It has `error`, the
  // message of the field under the cursor, or null.
  const fieldListRows = (text, cursor, library, options = {}) => {
    showsField(library, 'artist');
    const term = cursorTerm(text, cursor);
    let error = null;
    const seen = { host: false };
    for (const raw of rawTerms(text)) {
      if (raw.shape !== 'field') continue;
      const state = hostRule(seen, raw.name, raw.excluded, valueState(raw.name, raw.value, raw.excluded));
      if (raw.start > term.cursor || term.cursor > raw.end) continue;
      if (!showsField(library, raw.name, options)) continue;
      if (state.state === 'invalid') {
        error = state.error.message;
        break;
      }
    }
    const { partial } = term;
    if (partial.kind === 'name') {
      const start = term.range[0];
      const prefix = partial.prefix.toLowerCase();
      return {
        edit: { start, end: Math.max(term.cursor, start) },
        rows: prefix === '' ? [] : fieldTable
          .filter((row) => row.token.startsWith(prefix) && showsField(library, row.token.slice(0, -1), options))
          .map((row) => ({ field: row.token })),
        names: null,
        error,
      };
    }
    if (partial.kind === 'value') {
      const shown = showsField(library, partial.name, options);
      const typed = unquoteValuePrefix(partial.prefix);
      const lower = typed.toLowerCase();
      const token = `${partial.name}:`;
      return {
        edit: { start: partial.range[0], end: partial.range[1] },
        rows: shown
          ? wordsOf(partial.name).filter((word) => word.startsWith(lower)).map((value) => ({ field: token, value }))
          : [],
        names: shown && NAME_FIELDS.includes(partial.name) ? { field: token, prefix: typed } : null,
        error,
      };
    }
    return { edit: null, rows: [], names: null, error };
  };

  // The text and the cursor after the app applies `choice` at the UTF-16 offset
  // `cursor`, or null when the cursor has no field list range (musicindex ADR 0117
  // R-CORE-1). `choice` is a row of fieldListRows, or `{ name }` for a name row. A
  // field row writes its token. A value row writes the value word and a space. A
  // name gets quoteFieldValue and a space. The crate has the same function.
  const applyFieldRow = (text, cursor, choice) => {
    const { edit } = fieldListRows(text, cursor, 'present');
    if (edit === null) return null;
    let replacement;
    if (choice.name !== undefined) replacement = `${quoteFieldValue(choice.name)} `;
    else if (choice.value !== undefined) replacement = `${choice.value} `;
    else replacement = choice.field;
    return {
      text: text.slice(0, edit.start) + replacement + text.slice(edit.end),
      cursor: edit.start + replacement.length,
    };
  };

  // The note of the terms and their plan, or null when the Index part has no note
  // (musicindex ADR 0118 R-QUERY-8). `library` is `present` or `absent`. The first
  // field error comes first. An app with a Library gets no note for a query of
  // the Library only, because its Library rows show. `options` are the options of
  // the plan.
  const searchNote = (terms, queryPlan, library, options = {}) => {
    showsField(library, 'artist');
    const failed = terms.find((term) => term.kind === 'field' && term.state === 'invalid');
    if (failed) return note(message('search-cannot-run'), failed.error.message);
    switch (queryPlan.skip) {
      case undefined:
        return runnable(terms, options) ? null : needsAWord();
      case 'library_only':
        return library === 'present'
          ? null
          : note(message('search-library-only-title'), message('search-library-only-text'));
      case 'conflict':
        return note(message('search-no-results-title'), message('search-conflict-text'));
      case 'unsupported':
        return note(
          queryPlan.tokens.length === 0
            ? message('search-unsupported-empty')
            : message('search-unsupported-title', { tokens: tokenList(queryPlan.tokens) }),
          message('search-unsupported-text'),
        );
      case 'too_many_exclusions':
        return note(message('search-exclusion-limit-title', { count: INDEX_EXCLUSION_MAX }), message('search-exclusion-limit-text'));
      case 'role_unavailable':
        // The words of musicindex ADR 0118 R-QUERY-23 item 5.
        return note(message('search-role-unavailable-title'), message('search-role-unavailable-text'));
      case 'no_index_part':
        // A term that can run, with no request: the `kind:` values send none.
        // `kind:playlist` alone has a request form with no positive term, so it
        // needs a word (Stophammer ADR 0123 section 1).
        return runnable(terms, options) && !playlistsNeedAWord(terms, options) ? note(message('search-no-results-title'), message('search-no-index-rows-text')) : needsAWord();
      default:
        return needsAWord();
    }
  };

  // The note for a field that the Index request of an entity leaves out, or null
  // (musicindex ADR 0118 R-QUERY-8). Only a plan that sends has this note. Each
  // field token comes one time, in text order. The Track request has a note only for
  // `kind:playlist` (R-QUERY-22 item 2).
  const scopeNote = (terms, queryPlan, entity) => {
    if (queryPlan.skip !== undefined || queryPlan[entity] !== null) return null;
    if (entity !== 'feed' && entity !== 'publisher' && entity !== 'track') return null;
    const tokens = [];
    for (const term of terms) {
      if (term.kind !== 'field' || term.excluded || term.state !== 'valid') continue;
      const alone = filtersOf([term]);
      // A `kind:` term with no Index request has kinds, so Publisher refuses it.
      const refused = alone === null ? entity === 'publisher' : refusedBy(entity, alone);
      if (refused && !tokens.includes(term.field)) tokens.push(term.field);
    }
    // With no positive field as the cause, name each excluded field that the
    // entity drops. A publisher drops `not_release` (musicindex ADR 0112
    // R-QUERY-18 item 5). A feed and a track drop `not_role` (Stophammer ADR 0124
    // section 3).
    const dropped = entity === 'publisher' ? 'release:' : 'role:';
    if (tokens.length === 0
      && terms.some((term) => term.kind === 'field' && term.excluded && term.state === 'valid' && term.field === dropped)) {
      tokens.push(dropped);
    }
    return note(
      message(`search-scope-${entity}-title`, { tokens: tokenList(tokens), count: tokens.length }),
      message(`search-scope-${entity}-text`, { count: tokens.length }),
    );
  };

  // The examples of exampleQueryList whose plan with `options` sends an Index
  // request, in the order of the list (musicindex ADR 0118 R-QUERY-21 item 7).
  const exampleQueries = (options = {}) => exampleQueryList
    .filter((text) => plan(parse(text), options).skip === undefined);

  return { fieldTable, kindLabel, parse, scope, indexQ, runnable, plan, releaseKind, fieldListRows, applyFieldRow, searchNote, scopeNote, exampleQueries };
}
