# Windows x64 Distribution

GitHub Actions runs the core tests, builds the editor, creates the NSIS installer and uploads the `.exe`, `.exe.sig` and `latest.json` to the tagged release. Before generating the manifest, the build verifies the installer's Minisign signature against the updater's public key and checks the authenticated version against the release tag. The publish step repeats signature verification on the files it will upload. GitHub generates the release notes. The release goes live after the files finish uploading. [Workflow](../.github/workflows/release.yml) · [GitHub CLI](https://cli.github.com/manual/gh_release_create)

To package a candidate for validation, run the workflow manually on the candidate branch with `package_only` enabled. Enter the version from the package manifests with a `v` prefix, such as `v3.0.0-rc.1`. Download `windows-x64-validation` from the run to get the installer, update signature, manifest, installer SHA-256 and source commit. Record the hash and source commit with the Windows test results. The manifest uses the eventual release URL, so downloading through the public updater still requires publishing the release.

The Tauri updater checks the signature and signed version using the public key embedded in the app. On startup and from **About** (`Sobre`), the editor checks the GitHub release marked **Latest**. Published betas and release candidates keep their version suffix and use the same update channel. Development builds can run offline without updater configuration. [Tauri updater](https://v2.tauri.app/plugin/updater/)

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

After the job completes, check that the release has all three files and a description. The tag triggers a fresh build. Use the `windows-x64-validation` artifact from the publishing run to record the source commit and compare the SHA-256 of the public installer with that run's `SHA256SUMS.txt`. Open the public manifest from the **Latest** endpoint, check its version and test the update from an older version signed with the same key pair. If an upload failure leaves a draft, inspect the artifacts and remove only the incomplete GitHub draft before rerunning the job for the same tag. [Distribution validation checklist (Portuguese)](release-validation.md#distribuição-pública)
