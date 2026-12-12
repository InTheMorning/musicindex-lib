# iPhone Library Fixtures

The source is Rainbrook commit `c492368fad9fd2b4427004666a794ff54415561d`.
The tool imports `RainbrookCore` and uses its Codable types with `JSONEncoder()`.
The titles, GUIDs, URLs, and recipient data are invented.

Use this command from the musicindex-lib root:

```sh
bash api/cases/library/make-fixtures/run.sh
```

Set `RAINBROOK_SOURCE` to use a different source folder.
Use the recorded Rainbrook commit.
The script writes build output into `target/library-fixtures`.
The Rainbrook build uses its existing `.build` folder.
The script does not edit the Rainbrook source files.

`swift build --target RainbrookCore` passed on Linux.
The tool links the Swift object files and the vendored Rust static library.
The existing `libRainbrookCore.a` had duplicate Rust symbols, so the tool uses `RainbrookCore.o` and `MusicIndexFFI.o`.
No binding stub is necessary.

The older fixture has no `releaseKind` or `trackCount`.
Its fields use the stored form from before Rainbrook commit `39a84cd`.
Each Library fixture contains fractional date values.
The current fixture also contains a private source and value blocks.


## Download Fixtures

The download source is Rainbrook commit `530cfdb`.
Use this command to write only the two download fixtures:

```sh
bash api/cases/library/make-fixtures/run.sh --downloads-only
```

The script reads the pinned `DownloadQueue.swift` into `target/library-fixtures`.
It excludes only the initializer that takes a Library track.
The stored types and encoder stay unchanged.
The tool uses `DownloadQueue` and `Set<String>` with the Swift encoder.

The queue contains the states `queued`, `running` and `failed`.
The `failed` entry has three tries.
Each audio URL contains an example query parameter.
This mode does not write the Library fixtures or change the Xcode repository.
