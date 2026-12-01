# Windows x64 Distribution

GitHub Actions runs the core tests, builds the editor, creates the NSIS installer and uploads the `.exe`, `.exe.sig` and `latest.json` to the tagged release. GitHub generates the release notes. The release goes live after the files finish uploading. [Workflow](../.github/workflows/release.yml) · [GitHub CLI](https://cli.github.com/manual/gh_release_create)

The Tauri updater checks the signature and signed version using the public key embedded in the app. The editor checks the latest stable GitHub release on startup and from **About** (`Sobre`). A tag such as `v3.0.0-beta.11` publishes a preview and leaves the stable channel on its current version. Development builds can run offline without updater configuration. [Tauri updater](https://v2.tauri.app/plugin/updater/)

## Initial GitHub setup

1. After running `npm ci`, generate the key pair with `npm run tauri -- signer generate --write-keys PATH_OUTSIDE_THE_REPOSITORY`. Keep a protected backup of the private key and password. Distributed installers trust the embedded public key, so use the same key pair for subsequent releases.
2. In **Settings → Secrets and variables → Actions**, create the `TAURI_UPDATER_PUBLIC_KEY` variable with the contents of the `.pub` file. Add the private key contents as the `TAURI_SIGNING_PRIVATE_KEY` secret. If the key has a password, add `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
3. Confirm the repository can publish public releases. The production updater downloads the manifest and installer without authentication. Tauri signing authenticates packages for the updater. Windows Authenticode signing uses a separate certificate.

## Publishing

Keep the version consistent across `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `src-tauri/Cargo.lock`. Update the release notes and compatibility matrix based on the available validation results. Create and push a tag for the release commit. For an approved `3.0.0` release, run the following commands.

```powershell
git tag -a v3.0.0 -m "CM 01/02 Save Editor v3.0.0"
git push origin v3.0.0
```

If pushing a tag does not start a run, open **Actions → Distribuição para Windows → Run workflow** on `main` and enter the existing tag. The job checks out that tag to build the release.

After the job completes, check that the release has all three files and a description. For a stable release, open the public manifest, check its version and test the update from an older version signed with the same key pair. If an upload failure leaves a draft, inspect the artifacts and remove only the incomplete GitHub draft before rerunning the job for the same tag. [Distribution validation checklist (Portuguese)](release-validation.md#distribuição-pública)
