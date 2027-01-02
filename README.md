# musicindex-lib

Shared code for the Music Index apps: musicindex.org, musicindex-studio, HitIt,
stophammer, musicindex-live-relay and musicindex-live-publisher.

Each folder holds one subject:

- `search`: the query crate and the query module for the website.
- `fit`: the browser fit check for the website and Studio.
- `value`: the split crate.
- `node`: the check of a node address and the service bases.
- `feed`: the feed parse with no network call.
- `build-info`: the build values crate.
- `tags`: the tag crate for audio files.
- `transcript`: the parser for transcript and lyrics files.
- `chapters`: the JSON chapter file and the times of the songs of an episode.
- `fetch`: the remote item read and the enclosure download.
- `fetch-guard`: the address test and the guarded fetch.
- `convert`: the WAV to FLAC converter and the MP3 converter.
- `runner-common`: the shared code of the server runners.
- `publisher`: the publisher kind, the row text and the link state.
- `relay-client`: the client of the live relay.
- `stream`: the stream metadata and the HLS playlists.
- `nwc`: the Nostr Wallet Connect messages.
- `moodbar`: the colors of the seek bar of a track.
- `api`: the client of the musicindex API and the shared logic of the phone apps.
- `api-codegen`: the tool that writes the response types of `api`.
- `ffi`: the Swift and Kotlin binding crate for the client apps.
- `wasm`: the WebAssembly binding crate for a web player.

`AGENTS.md` gives the decision records of each folder. The `README.md` of a folder gives its
boundary to the apps, its commands and its open choices. The shared
brand files, fonts, icons and tokens are in
[musicindex-assets](https://github.com/InTheMorning/musicindex-assets).

## License

The license of the code is the GNU Affero General Public License version 3 only, in `LICENSE`.
`LICENSE-EXCEPTION` adds a permission in agreement with section 7 of that license. It lets a
person convey the code through an app store, if the source is also public. musicindex
ADR 0115 owns this permission.
