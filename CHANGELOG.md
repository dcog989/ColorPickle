# Changelog

Version history of notable project changes, using [conventional commits](https://www.conventionalcommits.org/):

- - -
## v0.16.2 - 2026-12-28
#### Bug Fixes
- (**deps**) update zbus to 6.9 and ignore RUSTSEC-2026-0724 for accesskit's zbus 5 - (95553d0) - dcog989
#### Miscellaneous Chores
- (**deps**) bump taiki-e/install-action from 2.91.3 to 2.91.8 - (b00d3eb) - dependabot[bot]
- (**deps**) bump taiki-e/install-action from 2.90.19 to 2.91.3 - (5bcf508) - dependabot[bot]
- updates - (2b9e51d) - dcog989

- - -

## v0.16.1 - 2026-12-14
#### Bug Fixes
- (**capture**) capture the KWin monitor by name instead of a scaled-off area - (f05a044) - dcog989
- (**color**) honour Practical/Precise in Oklch, Oklab and P3 - (c0c22d5) - dcog989

- - -

## v0.16.0 - 2026-12-14
#### Features
- (**color**) offer Okhsl as a copy format and an input - (0b6a27f) - dcog989
#### Bug Fixes
- (**about**) keep the window up for a popup Escape and surface a failed open - (d87cb84) - dcog989
- (**about**) close About when a pick starts - (cd13b3d) - dcog989
- (**capture**) take only the current wl_output mode - (6f4af6f) - dcog989
- (**capture**) reject a portal screenshot path outside temporary storage - (ed111ed) - dcog989
- (**capture**) capture the monitor under the pointer - (8ffeda1) - dcog989
- (**capture**) keep the wrapped cause in capture error messages - (9515580) - dcog989
- (**clipboard**) wait for the helper before reporting a copy - (1d82d24) - dcog989
- (**color**) round the Okhsl text to the selected precision - (465f7a2) - dcog989
- (**color**) keep cusp pixels through the Okhsl round trip - (78f3ae8) - dcog989
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**color**) round-trip every copy format for saturated colours - (c8a3b36) - dcog989
- (**desktop-integration**) retire the generated entry when a package install appears - (5be3d67) - dcog989
- (**history**) keep the newest pick in front after a merge - (513dc69) - dcog989
- (**history**) let a failed save replace the pick confirmation - (4813f6b) - dcog989
- (**history**) treat greys as one colour whatever the hue - (4c47cdf) - dcog989
- (**overlay**) clear the drag anchor without a pointer and back the banner - (810240f) - dcog989
- (**persistence**) back up unreadable files and flush the save directory - (e548775) - dcog989
- (**startup**) honour --log-level early and skip state for the picker - (f53dbf7) - dcog989
- (**theme**) paint the input caret in the text color - (79d5c7e) - dcog989
- (**ui**) select the colour on the click that focuses the input - (01d1a33) - dcog989
- (**ui**) restore the field when the entry does not parse - (535f663) - dcog989
- (**ui**) keep Escape in the colour field from closing the window - (369672b) - dcog989
#### Performance Improvements
- (**overlay**) sample a large drag region instead of every pixel - (26b3a64) - dcog989
#### Documentation
- (**about**) report the capture backends - (22aa840) - dcog989
#### Tests
- (**capture**) cover the compaction guards - (950cb7b) - dcog989
- (**completion**) guard the first-token rule with a later word - (6d8e525) - dcog989
- (**pixels**) cover the pointer-to-pixel mapping - (00021cb) - dcog989
#### Refactoring
- (**overlay**) split the painters into a submodule - (a43b49e) - dcog989
- (**picker**) drop the ready event, whose toast the hidden window never painted - (1e14842) - dcog989
- (**settings**) order the format menu alphabetically - (b86903e) - dcog989
- (**slider**) drop the unused response from column - (340d66b) - dcog989
#### Miscellaneous Chores
- (**deps**) bump taiki-e/install-action from 2.90.13 to 2.90.19 - (d1ff7f4) - dependabot[bot]
- (**deps**) bump actions/setup-go from 7.0.0 to 7.1.0 - (2f7940c) - dependabot[bot]
- (**template**) exclude .copier-answers.yml from yamlfmt - (dbb1ce3) - dcog989
- updates - (58f9a05) - dcog989

- - -

## v0.15.2 - 2026-12-07
#### Bug Fixes
- (**taplo**) match excludes in nested directories - (f747615) - dcog989
#### Build system
- (**deps**) bump taiki-e/install-action from 2.90.11 to 2.90.13 - (56e3bcc) - dependabot[bot]
#### Continuous Integration
- (**release**) disable Go module cache - (2fca961) - dcog989
- (**release**) extract notes from the committed CHANGELOG - (95397ee) - dcog989
- disable setup-go module cache - (7b29b28) - dcog989
#### Miscellaneous Chores
- (**cog**) add the cog.toml header - (a15728e) - dcog989
- (**cog**) adopt the minimal cog.toml format - (6f27cbd) - dcog989
- (**deps**) set dependabot commit prefix - (fe090da) - dcog989
- updates - (2daf7e2) - dcog989
- sync formatter setup from scaffold - (398ae8b) - dcog989
- sync .gitignore from scaffold - (77cd76d) - dcog989

- - -

## v0.15.1 - 2026-12-01
#### Bug Fixes
- (**ci**) install just in the commit-message job - (e0eb6f7) - dcog989

- - -

## v0.15.0 - 2026-12-01
#### Features
- (**lint**) spell check with typos - (90f3332) - dcog989
- (**ui**) complete colour input and name the interactive widgets - (f6b4e9f) - dcog989
#### Build system
- (**deps**) update eframe, zbus and lucide-icons - (4dec358) - dcog989
- (**deps**) bump taiki-e/install-action from 2.90.8 to 2.90.11 - (52d5ce6) - dependabot[bot]
- (**deps**) bump actions/attest-build-provenance from 2.4.0 to 4.2.2 - (77980e4) - dependabot[bot]
- (**deps**) bump taiki-e/install-action from 2.90.3 to 2.90.8 - (ab1a1ae) - dependabot[bot]
#### Continuous Integration
- align the workflows, justfile and packaging with the scaffold - (406e4d5) - dcog989
#### Refactoring
- (**about**) refine the layout - (9a1f22d) - dcog989
#### Miscellaneous Chores
- create updates, docs tweaked - (066a238) - dcog989

- - -

## v0.14.0 - 2026-11-27
#### Features
- (**ui**) keep nine history swatches - (89f6cd7) - dcog989
- register the AppImage in the desktop menu - (e6c8d8a) - dcog989
#### Continuous Integration
- harden the release pipeline - (aa1139a) - dcog989
- install just in the package job - (f5ac107) - dcog989
#### Refactoring
- (**about**) refined layout - (18f185d) - dcog989
#### Miscellaneous Chores
- colour -> color, tweak tooltips - (666d893) - dcog989
- updates - (a0e3622) - dcog989
- sync with scaffold - (ea5e7bc) - dcog989

- - -

## v0.13.1 - 2026-11-21
#### Bug Fixes
- (**ui**) keep magnifier on the cursor up to the screen edge - (e470c0f) - dcog989
- (**ui**) vertically centre the about log level label - (a028229) - dcog989
- (**ui**) toggle the About window from its main-window button - (cc5e2df) - dcog989
- (**ui**) drop Ctrl+C hint from about copy tooltip - (ec261c3) - dcog989
#### Documentation
- readme refined - (68b4b1c) - dcog989
#### Miscellaneous Chores
- (**build**) call just from the git hooks - (89cb7fa) - dcog989
- (**build**) call just from the git hooks - (8a668fd) - dcog989
- (**build**) close the remaining raw-command gaps - (fec8b30) - dcog989
- (**build**) call the just recipes from CI, hooks and docs - (7b2b6d7) - dcog989
- (**build**) wrap the remaining dev scripts in just - (8a4f193) - dcog989
- (**build**) add an update recipe - (5606039) - dcog989
- (**build**) route the dev and CI commands through just - (7672634) - dcog989
- updates - (70ba6b2) - dcog989
- updates, readme refined - (62adec4) - dcog989

- - -

## v0.13.0 - 2026-11-16
#### Features
- (**picker**) add a magnifier zoom setting - (1f09a2f) - dcog989
#### Bug Fixes
- (**overlay**) repaint every frame so the picker keeps pace with the display - (514faa8) - dcog989

- - -

## v0.12.1 - 2026-11-16
#### Bug Fixes
- (**about**) open files, not their paths, refined - (0104748) - dcog989
- (**overlay**) stop throttling the single-pixel readout - (81c2d99) - dcog989

- - -

## v0.12.0 - 2026-11-16
#### Features
- (**logging**) add colorpickle.latest.log symlink to the current log file - (fc03607) - dcog989
- (**ui**) rework the About panel into a support page - (1b5f671) - dcog989
#### Bug Fixes
- (**ui**) enable eframe accesskit so screen readers can see the window - (2119b40) - dcog989
#### Build system
- (**deps**) bump taiki-e/install-action from 2.90.2 to 2.90.3 - (1e26e19) - dependabot[bot]
#### Refactoring
- (**about**) refine log lines - (f02a971) - dcog989

- - -

## v0.11.0 - 2026-11-16
#### Features
- (**ui**) copy environment info from the About panel - (7136adf) - dcog989
- (**ui**) open the folder for a path in the About panel instead of copying it - (2d9bbd6) - dcog989
#### Bug Fixes
- (**persistence**) clean up the temporary file when a save fails - (2a3b7dc) - dcog989
- (**ui**) open the main window in a fresh process after a picker-first pick - (31e8ea5) - dcog989
#### Miscellaneous Chores
- tidy - (cb95663) - dcog989

- - -

## v0.10.0 - 2026-11-09
#### Features
- (**packaging**) publish a tarball that installs to /usr - (46da8da) - dcog989
#### Bug Fixes
- (**ui**) tint the selection from the swatch instead of inverting it - (e5ecc35) - dcog989
- (**ui**) stop overriding per-widget text so selected dropdown rows stay readable - (73053a9) - dcog989
#### Miscellaneous Chores
- crate updates - (dfea07f) - dcog989

- - -

## v0.9.3 - 2026-11-08
#### Continuous Integration
- invalidate stale rust cache - (167b9d6) - dcog989

- - -

## v0.9.2 - 2026-11-08
#### Bug Fixes
- (**ui**) enable system clipboard and make text selection visible - (f727166) - dcog989

- - -

## v0.9.1 - 2026-11-07
#### Bug Fixes
- (**capture**) migrate the KWin backend to the zbus 6 async API - (c03040e) - dcog989
#### Performance Improvements
- (**ui**) stop rebuilding the hidden main window while the picker is open - (5a369ef) - dcog989

- - -

## v0.9.0 - 2026-11-01
#### Features
- (**ui**) add log level dropdown to the about window - (6f3142d) - dcog989
#### Bug Fixes
- (**capture**) pick from the full-resolution frame and never stack or hang captures - (e201cd1) - dcog989
- (**clipboard**) keep the selection alive after the window closes - (147a96f) - dcog989
- (**history**) keep removed swatches from coming back on save - (3bcc4f7) - dcog989
- (**history**) keep picks another instance wrote before this one loaded - (b3ad58f) - dcog989
- (**icons**) resolve the folder icon by theme name - (abbfcc4) - dcog989
- (**persistence**) stop concurrent saves from clobbering each other - (87289d3) - dcog989
- (**persistence**) move a malformed file aside and flush the temp file before replacing it - (859b4b5) - dcog989
- (**ui**) make hover and active states legible on any picked colour - (480c8c4) - dcog989
- (**ui**) size the format dropdown to show every format without scrolling - (063a366) - dcog989
- (**ui**) sample slider gradient per pixel row so rounded caps follow the arc - (8a9bef6) - dcog989
- (**ui**) keep text that does not parse - (7ce20e3) - dcog989
- (**ui**) keep history newest-first across instances - (32eaaec) - dcog989
- (**ui**) stop Ctrl, Alt and Shift + digit from copying a colour - (ceaf2a1) - dcog989
#### Performance Improvements
- (**pixels**) sum a selection row by row instead of per pixel - (5032b61) - dcog989
- (**ui**) throttle the live region average - (eee2cf4) - dcog989
#### Documentation
- (**changelog**) fold v0.8.1 into the 0.9.0 release - (0c3faf2) - dcog989
- (**readme**) document the development tooling - (685426c) - dcog989
- document configuration, CLI flags and clipboard helper - (54feb97) - dcog989
- agents.md refined - (1acac70) - dcog989
- add new screenshot to readme - (98d3458) - dcog989
#### Build system
- (**just**) check formatting in just check - (814ffa1) - dcog989
- add justfile for build, check, install and package - (f3b2048) - dcog989
#### Continuous Integration
- (**release**) publish the changelog section as the release body and asset - (da951fa) - dcog989
- test and package what ships - (0b802a1) - dcog989
#### Refactoring
- (**color**) keep one 8-bit sRGB conversion instead of four - (8cdc803) - dcog989
- (**logging**) keep info to one line per pick, move capture detail to debug - (6b3cbbf) - dcog989
- (**theme**) drop the theme setting that every colour override cancelled out - (6411a3a) - dcog989
#### Miscellaneous Chores
- (**deps**) remove cargo from dependabot - (96d9b96) - dcog989
- (**deps**) let dependabot update cargo crates - (ae8d244) - dcog989
- (**hooks**) run the hooks on manifest changes - (a33a75d) - dcog989
- (**icons**) keep the svg with the other assets - (5bc0b2b) - dcog989
- (**icons**) make the root svg the icon source - (96780dc) - dcog989
- (**packaging**) remove the in-tree AUR recipe that tracked 0.4.0 - (b9c40e3) - dcog989
- (**ui**) replace deprecated egui Id::new with Id::unique - (b16d144) - dcog989
- (**version**) v0.8.1 - (f5ece9a) - dcog989
- package updates - (213a167) - dcog989
- delete stale duplicate files - (0c7c142) - dcog989
- updates - (f5b3a23) - dcog989
- updates - (1a845f5) - dcog989
#### Style
- apply rustfmt - (2fc01cc) - dcog989

- - -


## v0.8.0 - 2026-10-15
#### Features
- (**color**) reorder copy formats and swap CIELAB for HSV and P3 - (cff3edd) - dcog989
- (**color**) widen precise-mode decimals for RGB, HSL and CMYK - (7bedf6c) - dcog989
- (**ui**) show the log level beside the Logs path in About - (e6d73f9) - dcog989

- - -

## v0.7.0 - 2026-10-15
#### Features
- (**state**) persist history at full precision, switch current color on precision toggle - (2096040) - dcog989
- (**ui**) keep full precision on picked pixel and region averages - (efa4268) - dcog989
#### Bug Fixes
- (**color**) show precise hue to two decimals for Okhsl and Oklch - (0d1e3ca) - dcog989
- (**ui**) hold widget fills and popups above the APCA contrast floor - (658bd3d) - dcog989
#### Refactoring
- more better words - (a738dfc) - dcog989
#### Miscellaneous Chores
- update screenshot - (85451b4) - dcog989

- - -

## v0.6.0 - 2026-10-14
#### Features
- (**config**) add Practical/Precise precision selector for copied values - (69837dd) - dcog989
#### Bug Fixes
- (**color**) separate colour components with spaces instead of commas - (790d3b4) - dcog989
#### Miscellaneous Chores
- updates - (2e6618b) - dcog989

- - -

## v0.5.3 - 2026-10-13
#### Bug Fixes
- (**ui**) capture before opening a window on a picker-first launch - (326be1f) - dcog989
#### Documentation
- agents.md refined - (7e002a3) - dcog989
#### Miscellaneous Chores
- updates - (665f305) - dcog989

- - -

## v0.5.0 - 2026-10-13
#### Features
- (**config**) add log_level config key with CLI and RUST_LOG override - (ff459d3) - dcog989
- (**logging**) add rotating file log and --log-level - (d20bf3f) - dcog989
- (**logging**) add rotating file log and --log-level - (02be175) - dcog989
- (**logging**) add rotating file log and --log-level - (5c80e7e) - dcog989
- (**ui**) add-colour to a '+' button beside the input field - (0d5ce24) - dcog989
- (**ui**) remove palette history swatches via a hover 'x' - (5a50c9e) - dcog989
- (**ui**) show swatch tooltips in the active color format - (0ff0129) - dcog989
- (**ui**) double the palette history swatch size - (ba571be) - dcog989
- (**ui**) add about panel with logo, version and file paths - (693a953) - dcog989
#### Bug Fixes
- (**capture**) apply clippy fixes to the portal and X11 paths - (0191e8c) - dcog989
- (**capture**) try the next backend when one returns an empty frame - (061cc9c) - dcog989
- (**capture**) guess the portal image format from the file contents - (2f55e38) - dcog989
- (**capture**) use a named case struct in the orientation test table - (5631428) - dcog989
- (**capture**) crop the portal frame to the pointer's monitor - (ae29545) - dcog989
- (**capture**) select the ext-image output from the pointer via XWayland - (9135a1c) - dcog989
- (**color**) reject non-finite numbers in the color parser - (6808268) - dcog989
#### Performance Improvements
- (**build**) trim unused eframe default features and prune the lockfile - (651e0d1) - dcog989
- (**build**) optimise dependencies and emit line-table debug info in dev profile - (dc2f47a) - dcog989
- (**capture**) write X11 pixels straight into the RgbaImage buffer - (338417a) - dcog989
- (**picker**) cache the drag average and repaint only on input while picking - (e8cec30) - dcog989
#### Documentation
- agents.md refined - (f866acd) - dcog989
- agents.md refined - (96a8474) - dcog989
#### Tests
- (**capture**) pin orientation against all eight frame transforms - (ab232bb) - dcog989
- (**config**) pin config round-trip and history de-duplication - (59b8d00) - dcog989
#### Build system
- (**aur**) verify the source tarball checksum and narrow the aur ignore rules - (4e200d6) - dcog989
- (**ci**) link with mold in the ci and release workflows - (081fd77) - dcog989
- (**ci**) reuse cached cargo registry and target in the release packaging job - (c04f00e) - dcog989
- (**release**) stop bumping the aur recipe from cog pre-bump hooks - (3d83be2) - dcog989
- align lefthook with ci commands and mark the package as its own workspace - (a581f8c) - dcog989
- pin the toolchain to 1.99.0 and verify the msrv in ci - (f6e1024) - dcog989
#### Continuous Integration
- cache cargo registry and target in clippy and test jobs - (dbcc7c8) - dcog989
#### Refactoring
- (**capture**) call pollster::block_on directly - (272fcf6) - dcog989
- (**capture**) decode portal file URIs with percent-encoding instead of url - (1ff2d83) - dcog989
- (**capture**) drop the unused capture entry point - (8894eec) - dcog989
- (**capture**) share one stride-compaction and swizzle helper between backends - (13cc688) - dcog989
- (**config**) move pick history to XDG state dir - (fd9053a) - dcog989
- (**ui**) route picker-first through the window's picker path - (a001c28) - dcog989
#### Miscellaneous Chores
- cargo fmt - (a2821a0) - dcog989
- updates - (2ee000f) - dcog989

- - -

## v0.4.0 - 2026-10-06
#### Features
- (**history**) persist palette history across restarts - (715abf6) - dcog989
- (**picker**) show selected color value beside the magnifier - (717f1b4) - dcog989
#### Documentation
- readme refined - (b05f1f2) - dcog989
#### Miscellaneous Chores
- updates - (f882ec3) - dcog989
- add logo to root - (d02dc95) - dcog989

- - -

## v0.3.0 - 2026-10-03
#### Features
- (**capture**) target the overlay at the captured output - (24e547e) - dcog989
- (**ui**) default main window color to okhsl(116 78% 63%) - (3c64de4) - dcog989
#### Bug Fixes
- (**capture**) error when the ext-image output's logical size is unknown - (1ba88f3) - dcog989
- (**capture**) reject a short stride in the ext-image frame reader - (a50681f) - dcog989
- (**capture**) query the pointer only on X11 - (41f15d1) - dcog989
- (**packaging**) disable startup notification so the launch-feedback logo is not captured - (d714be9) - dcog989
- (**ui**) dismiss picker before dereferencing pointer - (dcdddcf) - dcog989
#### Performance Improvements
- (**ui**) update only color-derived visuals while dragging - (5a9db62) - dcog989
#### Documentation
- readme tidy - (0df5b35) - dcog989
#### Build system
- (**dev**) apply the opt-level override to colorpickle itself - (fe27933) - dcog989
#### Refactoring
- (**capture**) query the pointer lazily per backend - (62d89dd) - dcog989
- change default color l - (dd5101f) - dcog989
#### Miscellaneous Chores
- updates - (3a65a86) - dcog989
- updates - (7464ed0) - dcog989
- readme install instructions - (218da0c) - dcog989
- updates - (99b67df) - dcog989
- ignore packaging/aur - (36ae154) - dcog989

- - -

## v0.2.3 - 2026-09-21
#### Bug Fixes
- (**ci**) attach package files to the release - (9cfc299) - dcog989
#### Build system
- ignore merge commits and push after bump - (bed28b6) - dcog989

- - -

## v0.2.2 - 2026-09-21
#### Build system
- ignore merge commits in cog - (b777fd8) - dcog989

- - -

## v0.2.1 - 2026-09-21
#### Bug Fixes
- (**packaging**) use a bare Exec for the AppImage desktop file - (3955d07) - dcog989
#### Documentation
- screenshot - (245bb9a) - dcog989
#### Build system
- (**deps**) bump actions/download-artifact from 4 to 8 - (76277c8) - dependabot[bot]
- (**deps**) bump actions/checkout from 4 to 7 - (eb88596) - dependabot[bot]
- (**deps**) bump actions/upload-artifact from 4 to 7 - (fe3935e) - dependabot[bot]
- (**deps**) bump softprops/action-gh-release from 2 to 3 - (9299b47) - dependabot[bot]

- - -

## v0.2.0 - 2026-09-21
#### Miscellaneous Chores
- (**version**) v0.1.0 - (f127dbe) - dcog989

- - -

## v0.1.0 - 2026-09-21
#### Features
- (**capture**) add an ext-image-copy-capture Wayland backend on its own connection - (70eff9c) - dcog989
- (**capture**) implement the X11 xcap backend - (91097bb) - dcog989
- (**capture**) add KWin ScreenShot2 capture backend - (919c49f) - dcog989
- (**color**) add input field and colour parser - (cfeefe6) - dcog989
- (**color**) add CIELAB format, format shortcuts and copy icon - (dc2d71a) - dcog989
- (**packaging**) add keywords and a picker-first desktop action - (f2a49ce) - dcog989
- (**packaging**) add deb, rpm, AppImage and AUR distribution with release CI - (0df902c) - dcog989
- (**ui**) show APCA contrast against white and black - (e875e4d) - dcog989
- (**ui**) pick theme foreground with APCA contrast - (510c609) - dcog989
- (**ui**) use a pipette icon for the picker launcher instead of the logo - (cc8a4dd) - dcog989
- (**ui**) refined sliders - (dee4d15) - dcog989
- (**ui**) round widget, window, menu, and swatch corners - (204bcf6) - dcog989
- (**ui**) add colour-harmony palette row with clickable swatches - (26057f6) - dcog989
- (**ui**) add logo icon, ui refined - (75eaad3) - dcog989
- (**ui**) open the main window with the picked colour in picker-first mode - (e3cb5d7) - dcog989
- (**ui**) multiple refinements - (799d417) - dcog989
- (**ui**) pipette icon, ui spacing, ++ - (d267afa) - dcog989
- (**ui**) add pick history, bottom-row selectors and ESC-to-exit - (3b0a948) - dcog989
- (**ui**) move sliders to a full-height right-hand panel - (94ce58d) - dcog989
#### Bug Fixes
- (**capture**) import the x11rb Connection trait in the X11 backend - (a5f029f) - dcog989
- (**capture**) allocate shm buffers with memfd instead of a world-readable temp file - (34a0d3a) - dcog989
- (**capture**) reject empty frames at the capture boundary - (dff5885) - dcog989
- (**capture**) align monitor captures to logical geometry and output transform - (1928cf7) - dcog989
- (**capture**) wait for ext-image frames against a real wall-clock deadline - (bb888cb) - dcog989
- (**capture**) show the static-screenshot banner only for the portal fallback - (e883d0e) - dcog989
- (**capture**) stop leaving portal screenshots on disk - (c59b6ad) - dcog989
- (**capture**) stop the portal connection tying itself to a throwaway runtime - (5588524) - dcog989
- (**clipboard**) keep one clipboard instance alive across copies - (e895b98) - dcog989
- (**color**) avoid negative zero in decimal color components - (0140ae7) - dcog989
- (**color**) drop trailing zeros from decimal color formats - (4b5ef16) - dcog989
- (**color**) format HSL and Oklch hues as positive degrees - (f84e597) - dcog989
- (**config**) fall back to defaults and write the config atomically - (ffaeb28) - dcog989
- (**deps**) enable arboard wayland-data-control and drop unused wl-clipboard-rs - (b7f1551) - dcog989
- (**input**) only re-parse edited field and disambiguate percent parsing - (20bf74a) - dcog989
- (**logging**) default to info level in release builds - (1e66b41) - dcog989
- (**overlay**) drop the unconditional repaint and fit oversized frames to the GPU texture limit - (b947178) - dcog989
- (**overlay**) align the picker reticle with the sampled pixel - (8abe5c1) - dcog989
- (**overlay**) drop the no-op picker fullscreen re-request - (e06bf44) - dcog989
- (**overlay**) give the picker its own app id so it stops restoring the main window size - (a9e6414) - dcog989
- (**overlay**) magnify relative to logical screen size - (248f99f) - dcog989
- (**overlay**) magnify a square pixel region instead of stretching - (c62bb00) - dcog989
- (**overlay**) build selection fill from a const colour constructor - (994e783) - dcog989
- (**packaging**) use an absolute Exec so KWin authorizes ScreenShot2 - (4721a83) - dcog989
- (**packaging**) follow Arch Rust guidelines in the AUR PKGBUILD - (2823a0e) - dcog989
- (**packaging**) declare winit runtime X11/EGL libraries - (0bc9240) - dcog989
- (**packaging**) use the ColorPickle source directory in the AUR PKGBUILD - (bac8071) - dcog989
- (**picker**) hide the main window before capturing the frozen frame - (1af4b2d) - dcog989
- (**picker**) don't time out while the portal permission prompt is open - (ec13e9b) - dcog989
- (**picker**) size the overlay to the captured desktop bounds - (9461d70) - dcog989
- (**ui**) set the main window app_id to match the desktop file - (168a8e6) - dcog989
- (**ui**) assert format shortcut keys match the format list - (c616d96) - dcog989
- (**ui**) discard label responses in on_hover_ui closures - (c77de87) - dcog989
- (**ui**) don't let Escape close the window while editing the color field - (d84fc31) - dcog989
- (**ui**) toast font size - (8897384) - dcog989
- (**ui**) stabilise foreground contrast and apply the theme before the first frame - (fa1a61d) - dcog989
- (**ui**) derive foreground lightness from the background instead of a fixed shift - (2af8714) - dcog989
- (**ui**) keep the copy buttons on one row and set a minimum window width - (c2b0ec2) - dcog989
- (**ui**) drop the "Parsed color" toast on input blur - (38de72f) - dcog989
- (**ui**) theme popup and tooltip surfaces so text stays readable - (38bd910) - dcog989
- (**ui**) draw an eyedropper icon for the picker launcher - (98f4f2d) - dcog989
- (**ui**) use egui 0.36 Panel API for the slider panel - (07fa318) - dcog989
#### Performance Improvements
- (**capture**) swizzle frames in place and move them instead of cloning - (bdef4bf) - dcog989
- (**overlay**) compute the picked average only on release - (943a208) - dcog989
- (**slider**) sample gradients at 64 stops instead of per pixel row - (1be470a) - dcog989
- (**ui**) cache theme, min-size, and formatted strings; lazy tooltips - (f120197) - dcog989
#### Documentation
- (**agents**) absorb HLD rationale, drop HLD reference - (08ed14f) - dcog989
- (**agents**) fix capture backend description and dependency list - (97dd973) - dcog989
- (**agents**) correct capture backend description and key files list - (1d193ad) - dcog989
- (**readme**) add install section - (a0b526b) - dcog989
- (**readme**) make README user-facing - (4952848) - dcog989
- colour -> color - (5bcdce8) - dcog989
- note the KWin ScreenShot2 AppImage capture limitation - (d1fd7b2) - dcog989
- drop alpha from the design - (999556b) - dcog989
#### Build system
- (**deps**) enable only the png codec for image - (18da7e7) - dcog989
- (**profile**) add release LTO/strip and optimize dependencies in dev - (3368c5f) - dcog989
- declare rust-version and disable publishing - (06791e2) - dcog989
#### Continuous Integration
- build the release once and package all artifacts in one job - (8290fcc) - dcog989
- build with --locked before packaging deb/rpm - (80a5b29) - dcog989
- add fmt/clippy/test workflow and dependabot config - (2fbbec4) - dcog989
- scope the write token to the release job - (26dc5ab) - dcog989
#### Refactoring
- (**capture**) capture the cursor's single output - (d74a043) - dcog989
- (**capture**) drop desktop-rect plumbing and size overlay via fullscreen - (f3d2fc0) - dcog989
- (**capture**) replace xcap with an x11rb root-window grab - (405d93c) - dcog989
- (**capture**) unify the backend composite helpers - (99a7cb0) - dcog989
- (**capture**) use delegate_noop for event-less Wayland interfaces - (531b6be) - dcog989
- (**capture**) store required Wayland managers as non-optional - (393be4f) - dcog989
- (**capture**) decode portal screenshot URIs with url::Url - (9cad6b8) - dcog989
- <span style="background-color: #d73a49; color: white; padding: 2px 6px; border-radius: 3px; font-weight: bold; font-size: 0.85em;">BREAKING</span>(**capture**) replace CaptureBackend trait with capture() and backend table - (c2978d9) - dcog989
- (**color**) implement PartialEq for Okhsl - (0d5abb0) - dcog989
- (**config**) derive Default for Config - (9efcb19) - dcog989
- (**deps**) drop direct egui and tokio, block the portal future on pollster - (edcd273) - dcog989
- (**picker**) remove the colour value readout from the magnifier - (cafb08f) - dcog989
- (**ui**) sample slider gradient per stop - (69c20bc) - dcog989
- (**ui**) decompose main_window into toast, history, keys and panel modules - (4e835f8) - dcog989
- (**ui**) render icons with the lucide-icons font instead of custom drawing - (3f87356) - dcog989
- (**ui**) recreate the settings/palette/broom icons with original geometry - (96df6bb) - dcog989
- (**ui**) collapse nested if in the picker overlay - (ae0bd98) - dcog989
- (**ui**) add icon_slot and move Lucide icon data to ui::icons - (279ab3e) - dcog989
- (**ui**) derive slider gradients from a channel helper - (8f655a4) - dcog989
- (**ui**) drop redundant MAGNIFIER_PIXEL_SIZE constant - (125161f) - dcog989
- (**ui**) use Rc<Cell> for the picker outcome - (d85ad9b) - dcog989
- (**ui**) compute relative luminance via palette Xyz - (045de03) - dcog989
- (**ui**) extract pure pixel math into ui::pixels - (b009d3c) - dcog989
- (**ui**) split MainWindow::ui into panel methods; encapsulate Toast and History - (a07963a) - dcog989
- centralize color formatting and clipboard copy - (f410d2b) - dcog989
- fix clippy lints in capture backends and picker overlay - (007fe4a) - dcog989
- own LaunchMode in config and drop unused ColorFormat ValueEnum - (fea7e5a) - dcog989
#### Miscellaneous Chores
- (**hooks**) enforce conventional commit messages with cog verify - (1063522) - dcog989
- (**logging**) install a tracing subscriber and instrument the picker path - (9a91b3b) - dcog989
- (**release**) sync the version across Cargo.toml, PKGBUILD and .SRCINFO on bump - (ac80acb) - dcog989
- (**ui**) remove saturation tooltip - (3280da0) - dcog989
- fmt - (23f15b9) - dcog989
- format - (ce4a39b) - dcog989
- fmt - (c7674cc) - dcog989
- fmt - (d93c192) - dcog989
- remove winit - (e406927) - dcog989
- format - (01e0865) - dcog989
- updates - (7dbcaab) - dcog989
- launch - (8a42df3) - dcog989

- - -

Changelog generated by [cocogitto](https://github.com/cocogitto/cocogitto).
