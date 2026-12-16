# Optional Windows media tools

The default build works without this directory’s optional binaries. For recording and replay, supply your own Windows FFmpeg build and its matching license file.

```text
bin/ffmpeg.exe
bin/FFMPEG-LICENSE.txt
```

For a local installer with those files, run this from the repository root after `npm ci`.

```sh
npm run build -- --config src-tauri/ffmpeg.conf.json --bundles nsis --ci
```

Both files are ignored by Git. Check your chosen FFmpeg build’s distribution terms before sharing a binary package.
