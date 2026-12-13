# Capycoins App

## Play tiny games.
## Earn capycoins.

A cozy little arcade where every game puts a few more coins in your pocket. Hop in, the water’s warm.

## Desktop app updates

The desktop app checks GitHub Releases when it starts and every six hours while
it is running. When a newer version is available, it downloads and verifies the
signed update, installs it, and restarts the app. Release builds use the version
from the website repository's `version.txt`.

Use the **Update** button on the Settings page to check for and install an update
immediately instead of waiting for the next scheduled check.

The updater signing private key is stored as the `TAURI_SIGNING_PRIVATE_KEY`
GitHub Actions secret. Keep this secret: new releases must be signed with the
same key for installed apps to accept them.
