# LTKoi

Turn LeetCode progress into a male Halfmoon betta with koi marbling, or put it
beside a GitHub koi in a shared pond. Export a looping GIF for a profile README
and a self-contained website widget with occasional automatic flares, plus
hover, keyboard, and tap flaring.

| Mode    | Accounts          | Output                                     |
| ------- | ----------------- | ------------------------------------------ |
| `betta` | LeetCode          | A personalized Halfmoon betta              |
| `pond`  | LeetCode + GitHub | Betta and koi with independent development |
| `koi`   | GitHub            | The original GitHub activity koi           |

## See the latest fish

![Koi-marble Halfmoon betta exploring with smooth glides and occasional flares](docs/animation/betta.gif)

The betta explores a wider route with smooth glides, gentle turns, and moving
fins. It eases into bends and briefly spreads its fins and gill covers from time
to time before relaxing. The eight-second GIF loops seamlessly.

<details>
<summary>See the betta and GitHub koi together</summary>

![Exploring LeetCode betta and GitHub koi in their shared pond](docs/animation/pond.gif)

Each fish keeps its own swimming space and develops from its own account data.

</details>

These previews use synthetic data. The configured daily pond for this fork uses
**Hecker2026** on LeetCode and **Akshith-AI** on GitHub.

[View the live daily pond](fish/pond.gif) ·
[Refresh status and website bundle](https://github.com/Akshith-AI/git-koi/actions/workflows/refresh-fish.yml)

The animations above show the latest development version on
[`codex/betta-circular-laps`](https://github.com/Akshith-AI/git-koi/tree/codex/betta-circular-laps).
The published `v0.1.0` release predates these swimming and automatic-flare
improvements. To try this version locally, build the preview branch:

```sh
cargo install --git https://github.com/Akshith-AI/git-koi --branch codex/betta-circular-laps --locked
```

## Put a fish on your GitHub profile

1. Copy [examples/profile-workflow.yml](examples/profile-workflow.yml) into your
   profile repository as `.github/workflows/refresh-fish.yml`.
2. In that repository's **Settings → Secrets and variables → Actions →
   Variables**, add `LEETCODE_USERNAME` with your public LeetCode username.
3. Run **Refresh fish** from the Actions tab once.
4. Add this to your profile README:

   ```html
   <img
     src="fish/pond.gif"
     width="512"
     alt="My LeetCode betta and GitHub koi"
   />
   ```

The workflow runs daily at **05:23 UTC** and commits the GIF only when it
changes. To use a betta alone, set repository variable `LTKOI_MODE` to `betta`
and embed `fish/betta.gif`. For GitHub only, choose `koi` and embed
`fish/koi.gif`—no LeetCode username is required. `LTKOI_GITHUB_USERNAME`
overrides the repository owner.

The Action itself never commits or deploys anything. Your workflow owns those
steps. Its built-in GitHub token is sufficient; no LeetCode session cookie or
password is required.

## Use the Action in an existing workflow

```yaml
- uses: Akshith-AI/git-koi@v0.1.0
  id: fish
  with:
    mode: pond
    leetcode-username: YOUR_LEETCODE_USERNAME
    github-username: YOUR_GITHUB_USERNAME
    output-dir: fish
```

The Action supports Linux and macOS GitHub-hosted runners and downloads the
matching release binary with checksum verification. Pin the full release tag
above, or pin a commit SHA. [All settings and outputs](docs/getting-started.md).

## Run locally

Download the archive for your platform from
[LTKoi releases](https://github.com/Akshith-AI/git-koi/releases), verify its
`.sha256` file, extract it, and put `ltkoi` on your PATH. Or build from source
with Rust 1.88 or newer:

```sh
cargo install --git https://github.com/Akshith-AI/git-koi --tag v0.1.0 --locked
```

Collect a public profile and generate the betta:

```sh
ltkoi collect-leetcode YOUR_LEETCODE_USERNAME --output leetcode.json
ltkoi animate-betta leetcode.json --output-dir fish
```

For a shared pond, install the [GitHub CLI](https://cli.github.com),
authenticate with `gh auth login`, then:

```sh
ltkoi collect YOUR_GITHUB_USERNAME --output github.json
ltkoi animate-pond github.json leetcode.json --output-dir fish
```

Collection needs curl for LeetCode and an authenticated GitHub CLI for GitHub.
Rendering saved snapshots needs no network. Stills remain available through
`render-betta`; GitHub-only koi rendering uses `render`.

## Embed on a website

Copy the complete generated `fish/` folder to your static site and embed
`/fish/embed.html` in an iframe. The latest preview includes exploring swims,
independent fin movement, occasional automatic flares, hover/focus/tap flaring,
a pause button, and reduced-motion support. A README GIF shows the automatic
flare but cannot respond to hover.

Inside the generated widget, use `window.LTKoi.flare()` to trigger a brief flare
or `window.LTKoi.flare(2000)` for two seconds. Automatic flaring is on by
default; `window.LTKoi.setAutoFlare(false)` disables it, and passing `true`
restores it. For an iframe, call these through its same-origin content window.

[Website setup and examples](docs/animation.md) ·
[Fish traits and gallery](docs/betta.md) ·
[LeetCode data meanings and limits](docs/leetcode.md)

## Daily refresh settings

| Repository variable     | Default          | Meaning                                               |
| ----------------------- | ---------------- | ----------------------------------------------------- |
| `LEETCODE_USERNAME`     | Unset            | Public LeetCode username; required for betta/pond     |
| `LTKOI_MODE`            | `pond`           | `betta`, `pond`, or `koi`                             |
| `LTKOI_GITHUB_USERNAME` | Repository owner | Public GitHub account                                 |
| `LTKOI_PUBLISH_WIDGET`  | `false`          | Commit the full website bundle in addition to the GIF |

Every refresh attaches the complete output as a downloadable Actions artifact.
The profile example commits only the chosen GIF by default. Setting
`LTKOI_PUBLISH_WIDGET=true` also keeps the website assets in Git; hosting
remains under your website's control. Schedules can be delayed by GitHub and may
pause in inactive public repositories; a manual run is always available.

## Attribution and license

LTKoi adapts [git-koi](https://github.com/yalongwastaken/git-koi) by
[Anthony Yalong (@yalongwastaken)](https://github.com/yalongwastaken). The
original koi geometry, coat, movement, frame encoding, and supporting
history/collection pipeline originate from his MIT-licensed project. LTKoi adds
the LeetCode data source, original Halfmoon betta art, animation, shared pond,
and website controls.

The original copyright and permission notice are retained in [LICENSE](LICENSE).
See [NOTICE.md](NOTICE.md), [CHANGELOG.md](CHANGELOG.md), and the preserved
[upstream changelog](docs/upstream-changelog.md).

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for checks and browser tests,
[docs/releasing.md](docs/releasing.md) for the release process, and
[docs/roadmap.md](docs/roadmap.md) for implementation stages.
