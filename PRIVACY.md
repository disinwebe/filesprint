# Privacy policy

FileSprint has no telemetry, no analytics, no crash reporting and no accounts. It does not collect, store or send any information about
you, your files or how you use it.

This program will not transfer any information to other networked systems unless specifically requested by the user or the person
installing or operating it. The connections it can make are listed here, each with what starts it and how to turn it off.

| Connection | When | What is sent | How to turn it off |
|---|---|---|---|
| **Updates** | Never in this build: FileSprint has no update feed (one can be named at build time with `FILESPRINT_UPDATE_REPO`) | Nothing | Already off |
| **Add-ons** from GitHub (`github.com`) | Only when you install an add-on in Settings › Add-ons (the list of add-ons is built into the program) | An ordinary request for the file | Do not install add-ons |
| **Weather in the Dock** from Open-Meteo (`api.open-meteo.com`, `geocoding-api.open-meteo.com`) | Only when the experimental Dock is on AND you typed a city, or turned on "Use my location" (both off by default); every 30 minutes | The city you typed, or your position rounded to about a kilometre | Leave the city empty and "Use my location" off |
| **Web search** in HyperSearch | Only when you pick "Search the web" | Your search text, to the search engine you chose, in your browser | Do not pick a web result |
| **Ferry** (files to your other computers) | Only when you turn Ferry on (off by default) | Device discovery and the files you send, on your local network only, directly between your devices | Leave Ferry off |

Network folders, FTP servers and phones you open are reached because you opened them, with the credentials you gave Windows or the app.

## Third parties

When one of the connections above is used, that service's own privacy policy applies:
[GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement),
[Open-Meteo](https://open-meteo.com/en/terms#privacy), and the search engine you chose in Settings.

## Uninstalling

FileSprint is removed with Windows Settings › Apps › Installed apps › FileSprint › Uninstall (or `scoop uninstall filesprint` for the
Scoop copy). Your settings stay in `%APPDATA%\filesprint` until you delete that folder. Anything FileSprint changed in
Windows on your request (default file manager, Open / Save dialogs, the Dock) is given back when you turn it off in Settings.
