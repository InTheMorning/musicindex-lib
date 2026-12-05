# musicindex-lib

Shared code for the Music Index apps: musicindex.org, musicindex-studio, HitIt,
stophammer, musicindex-live-relay and musicindex-live-publisher.

Each folder holds one subject:

- `search`: the query crate and the query module for the website.
- `fit`: the browser fit check for the website and Studio.
- `value`: the split crate.
- `build-info`: the build values crate.
- `tags`: the tag crate for audio files.
- `transcript`: the parser for transcript and lyrics files.
- `fetch`: the remote item read and the enclosure download.
- `fetch-guard`: the address test and the guarded fetch.
- `convert`: the WAV to FLAC converter and the MP3 converter.
- `ffi`: the Swift and Kotlin binding crate for the client apps.
- `wasm`: the WebAssembly binding crate for a web player.

`AGENTS.md` gives the decision record of each folder and the apps that use it. The shared
brand files, fonts, icons and tokens are in
[musicindex-assets](https://github.com/InTheMorning/musicindex-assets).

## License

The license of the code is the GNU Affero General Public License version 3 only, in `LICENSE`.
`LICENSE-EXCEPTION` adds a permission in agreement with section 7 of that license. It lets a
person convey the code through an app store, if the source is also public. musicindex
ADR 0115 owns this permission.
