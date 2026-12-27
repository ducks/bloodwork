# Bloodwork on GitHub Pages

Run `make preview` with Python 3 and GNU Make, then open
http://127.0.0.1:8765/bloodwork/. The HTML, CSS, artwork and JSON live
in site/. Open the generated files in dist/pages/bloodwork/ to browse offline. No package installation,
external scripts, analytics or network requests are needed to render.

`make pages` combines site/layout.html with the HTML bodies listed in
scripts/pages.py, checks links, parses the data and stages the static site under dist/pages/bloodwork/. The workflow publishes the contents of
that directory at the project root. Keep all resource URLs relative. Leave
reference images, local result bundles and browser captures outside site/.

## Typography and color

The wordmark and headings use the Latin variable font from
@fontsource-variable/inter 5.2.5, served locally under the SIL Open Font
License in site/assets/inter-OFL.txt. The droplet uses the favicon as a mask.
The site starts in dark mode.
The switch saves that choice in local storage under `bloodwork.theme` when
available. Clear that key to restore the default.

## Publishing

Check that https://github.com/ducks/bloodwork is available to the intended
audience before launch. Confirm that the curated research extract and
artwork are approved for public release. In repository Settings → Pages,
select GitHub Actions as the source. After the workflow reaches main,
run **Publish Bloodwork Pages** manually from Actions on main. The
github-pages environment receives the deployed URL. With standard GitHub
project hosting the expected address is https://ducks.github.io/bloodwork/.
No custom domain is configured. Pushes and pull requests only check the
package. They do not deploy.

https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages

## Updating the evidence

The page describes revision 23ea8bc. site/observations.json contains
selected observations from three verified local runs. Each section
records its run ID. Verify the original directories with
`bloodwork results verify ID` before revising numbers. Compare both
normalized scheduler outputs for every case, check failure rows and
confirm the seed. The two trace examples use zero-based indices 16 and 25.
The compiler counts come from the JSON stdout fields in experiment 008,
and the semantic rejection codes from 010. Model bounds and exploration
counts come from the verification row named model.

Update prose and JSON together. Public BW accessions refer to studies,
independent of the CLI experiment numbers. List only studies with recorded observations and a verified run bundle.
Label pilots explicitly and keep planned work in ROADMAP.md.
Preserve study IDs even when that leaves gaps. The extract omits timings, host-specific logs
and private paths. It cannot replace a complete reproduction bundle.

Check the hero at 1536 × 1024 and narrow phone widths. Exercise direct
visits to each study, keyboard navigation, the data links and browser Back
in both themes. Give each new study a page and a link from studies.html.
The build rejects fragment links and unknown local destinations.

BW-002 has a separate site/pressure.json extract. After verifying and exporting
the four runs listed in scripts/pressure-pages.py, run that script to rebuild
the pilot data. Review the table and session sums against the extract. Its
measurements come from a dirty development checkout documented in
studies/BW-002/FINDINGS.md. The earlier two-test fixture remains separate.

For BW-002.5, follow studies/BW-002/repair-loop/PREPUB.md to verify the
collection. Compare the public extract with the verified local data using
`python3 -B studies/BW-002/repair-loop/publish_prepub.py results/prepub.vk7_6dxl | cmp - site/forgetting.json`.
Keep timing sessions and profiles separate when updating the article.

Keep the homepage, methodology and source guide useful across studies.
The directory lists study titles and statuses. Put individual examples,
commands, tool versions, measurements and data links on the study pages.

## Moist Research mount

The canonical site is https://research.getmoist.dev/bloodwork/. The
standalone GitHub Pages build serves as the source for the parent archive.
Keep Bloodwork’s Pages custom domain unset. Each `make pages` writes
dist/pages/bloodwork/project.json with hashes of the public files and prints
its own SHA-256. After the standalone site is published, review the pin and
enable the bloodwork table in the Moist Research data/projects.toml. The
parent’s manual Pages workflow verifies and copies the static files. No
project source, build tools or credentials are shared between the builds.
Update the pin and rerun the parent workflow to promote a new version.
