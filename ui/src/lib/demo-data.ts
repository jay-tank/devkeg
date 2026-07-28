// ============================================================
// DEMO DATA — NOT REAL / NOT LIVE
// The Devkeg backend only reports tool name/version/install-status.
// Everything else here (downloads, stars, CVEs, changelogs, health
// scores, dependency counts) is illustrative sample data used to
// showcase the UI. Do not treat these numbers as real.
// ============================================================

// npm/pip/cargo/system are the rich DEMO managers used only in the browser
// preview. mise/distro are the REAL managers the Tauri backend reports; they
// are included here so shared UI (ManagerBadge, MANAGER_META) renders in both
// modes.
export type Manager = "npm" | "pip" | "cargo" | "system" | "mise" | "distro";
export type UpdateType = "uptodate" | "minor" | "major" | "security" | "deprecated";
export type RiskLevel = "low" | "medium" | "high";
export type Severity = "none" | "low" | "moderate" | "high" | "critical";

export interface VersionPoint { version: string; date: string; }
export interface ChangelogEntry { version: string; date: string; type: "feature" | "fix" | "security" | "breaking"; note: string; }

export interface Pkg {
  id: string;
  name: string;
  manager: Manager;
  installed: string;
  latest: string;
  updateType: UpdateType;
  status: "installed" | "outdated" | "deprecated";
  security: { severity: Severity; count: number };
  license: string;
  weeklyDownloads: number;   // demo
  popularity: number;        // demo, 0..100
  lastUpdated: string;       // ISO
  releaseDate: string;       // ISO of installed release
  riskLevel: RiskLevel;
  depCount: number;
  isDev: boolean;
  deprecated: boolean;
  description: string;
  maintainer: string;
  repo: string;
  homepage: string;
  stars: number;
  forks: number;
  openIssues: number;
  healthScore: number;       // 0..100
  changelog: ChangelogEntry[];
  versionTimeline: VersionPoint[];
}

const cl = (entries: [string, string, ChangelogEntry["type"], string][]): ChangelogEntry[] =>
  entries.map(([version, date, type, note]) => ({ version, date, type, note }));

const tl = (points: [string, string][]): VersionPoint[] =>
  points.map(([version, date]) => ({ version, date }));

export const PACKAGES: Pkg[] = [
  {
    id: "react", name: "react", manager: "npm", installed: "18.2.0", latest: "18.3.1",
    updateType: "minor", status: "outdated", security: { severity: "none", count: 0 },
    license: "MIT", weeklyDownloads: 24_100_000, popularity: 99,
    lastUpdated: "2025-04-26", releaseDate: "2022-06-14", riskLevel: "low", depCount: 3,
    isDev: false, deprecated: false,
    description: "A declarative, component-based JavaScript library for building user interfaces.",
    maintainer: "Meta Open Source", repo: "https://github.com/facebook/react", homepage: "https://react.dev",
    stars: 228_000, forks: 46_600, openIssues: 1_040, healthScore: 96,
    changelog: cl([
      ["18.3.1", "2025-04-26", "fix", "Warn on deprecated lifecycle usage in strict mode."],
      ["18.3.0", "2025-04-25", "feature", "Added new deprecation warnings to ease the v19 upgrade."],
      ["18.2.0", "2022-06-14", "feature", "Concurrent rendering improvements."],
    ]),
    versionTimeline: tl([["18.0.0", "2022-03-29"], ["18.2.0", "2022-06-14"], ["18.3.0", "2025-04-25"], ["18.3.1", "2025-04-26"]]),
  },
  {
    id: "lodash", name: "lodash", manager: "npm", installed: "4.17.20", latest: "4.17.21",
    updateType: "security", status: "outdated", security: { severity: "high", count: 2 },
    license: "MIT", weeklyDownloads: 51_800_000, popularity: 98,
    lastUpdated: "2021-02-20", releaseDate: "2020-08-13", riskLevel: "high", depCount: 0,
    isDev: false, deprecated: false,
    description: "A modern JavaScript utility library delivering modularity, performance & extras.",
    maintainer: "John-David Dalton", repo: "https://github.com/lodash/lodash", homepage: "https://lodash.com",
    stars: 60_100, forks: 7_000, openIssues: 120, healthScore: 62,
    changelog: cl([
      ["4.17.21", "2021-02-20", "security", "Fixes prototype pollution (CVE-2021-23337, CVE-2020-28500)."],
      ["4.17.20", "2020-08-13", "fix", "Minor bug fixes."],
    ]),
    versionTimeline: tl([["4.17.15", "2019-07-19"], ["4.17.20", "2020-08-13"], ["4.17.21", "2021-02-20"]]),
  },
  {
    id: "express", name: "express", manager: "npm", installed: "4.18.2", latest: "5.1.0",
    updateType: "major", status: "outdated", security: { severity: "moderate", count: 1 },
    license: "MIT", weeklyDownloads: 34_900_000, popularity: 97,
    lastUpdated: "2025-03-31", releaseDate: "2022-10-08", riskLevel: "medium", depCount: 31,
    isDev: false, deprecated: false,
    description: "Fast, unopinionated, minimalist web framework for Node.js.",
    maintainer: "OpenJS Foundation", repo: "https://github.com/expressjs/express", homepage: "https://expressjs.com",
    stars: 66_200, forks: 15_100, openIssues: 180, healthScore: 84,
    changelog: cl([
      ["5.1.0", "2025-03-31", "breaking", "Express 5: dropped Node < 18, updated path-to-regexp."],
      ["4.18.2", "2022-10-08", "fix", "Security hardening for redirects."],
    ]),
    versionTimeline: tl([["4.17.1", "2019-05-25"], ["4.18.2", "2022-10-08"], ["5.0.0", "2024-09-10"], ["5.1.0", "2025-03-31"]]),
  },
  {
    id: "typescript", name: "typescript", manager: "npm", installed: "5.4.5", latest: "5.4.5",
    updateType: "uptodate", status: "installed", security: { severity: "none", count: 0 },
    license: "Apache-2.0", weeklyDownloads: 62_400_000, popularity: 99,
    lastUpdated: "2024-04-25", releaseDate: "2024-04-25", riskLevel: "low", depCount: 0,
    isDev: true, deprecated: false,
    description: "TypeScript is a superset of JavaScript that compiles to clean JavaScript output.",
    maintainer: "Microsoft", repo: "https://github.com/microsoft/TypeScript", homepage: "https://www.typescriptlang.org",
    stars: 101_000, forks: 13_400, openIssues: 5_800, healthScore: 94,
    changelog: cl([["5.4.5", "2024-04-25", "fix", "Bug fixes for inferred type predicates."], ["5.4.0", "2024-03-06", "feature", "Preserved narrowing in closures."]]),
    versionTimeline: tl([["5.3.3", "2023-11-30"], ["5.4.0", "2024-03-06"], ["5.4.5", "2024-04-25"]]),
  },
  {
    id: "vite", name: "vite", manager: "npm", installed: "5.2.0", latest: "6.0.3",
    updateType: "major", status: "outdated", security: { severity: "none", count: 0 },
    license: "MIT", weeklyDownloads: 18_700_000, popularity: 95,
    lastUpdated: "2024-12-02", releaseDate: "2024-03-15", riskLevel: "medium", depCount: 12,
    isDev: true, deprecated: false,
    description: "Next generation frontend tooling. Instant server start and lightning-fast HMR.",
    maintainer: "Evan You & Vite team", repo: "https://github.com/vitejs/vite", homepage: "https://vitejs.dev",
    stars: 68_000, forks: 6_100, openIssues: 640, healthScore: 91,
    changelog: cl([["6.0.3", "2024-12-02", "fix", "Environment API stabilization fixes."], ["6.0.0", "2024-11-26", "breaking", "New Environment API, Node 18+ required."]]),
    versionTimeline: tl([["5.0.0", "2023-11-16"], ["5.2.0", "2024-03-15"], ["6.0.0", "2024-11-26"], ["6.0.3", "2024-12-02"]]),
  },
  {
    id: "request", name: "request", manager: "npm", installed: "2.88.2", latest: "2.88.2",
    updateType: "deprecated", status: "deprecated", security: { severity: "moderate", count: 3 },
    license: "Apache-2.0", weeklyDownloads: 8_200_000, popularity: 60,
    lastUpdated: "2020-02-11", releaseDate: "2020-02-11", riskLevel: "high", depCount: 20,
    isDev: false, deprecated: true,
    description: "Simplified HTTP client. Fully deprecated — use fetch, axios, or got instead.",
    maintainer: "request (archived)", repo: "https://github.com/request/request", homepage: "https://github.com/request/request",
    stars: 25_600, forks: 3_100, openIssues: 130, healthScore: 34,
    changelog: cl([["2.88.2", "2020-02-11", "security", "Final release; project deprecated & archived."]]),
    versionTimeline: tl([["2.87.0", "2018-04-15"], ["2.88.0", "2018-08-09"], ["2.88.2", "2020-02-11"]]),
  },
  {
    id: "axios", name: "axios", manager: "npm", installed: "1.6.8", latest: "1.7.9",
    updateType: "minor", status: "outdated", security: { severity: "moderate", count: 1 },
    license: "MIT", weeklyDownloads: 52_000_000, popularity: 96,
    lastUpdated: "2024-12-04", releaseDate: "2024-04-15", riskLevel: "medium", depCount: 3,
    isDev: false, deprecated: false,
    description: "Promise-based HTTP client for the browser and Node.js.",
    maintainer: "axios team", repo: "https://github.com/axios/axios", homepage: "https://axios-http.com",
    stars: 105_000, forks: 10_900, openIssues: 620, healthScore: 88,
    changelog: cl([["1.7.9", "2024-12-04", "security", "Fixed SSRF & credential leak on redirect."], ["1.6.8", "2024-04-15", "fix", "Form-data edge cases."]]),
    versionTimeline: tl([["1.6.0", "2023-10-26"], ["1.6.8", "2024-04-15"], ["1.7.0", "2024-05-19"], ["1.7.9", "2024-12-04"]]),
  },
  {
    id: "svelte", name: "svelte", manager: "npm", installed: "5.0.0", latest: "5.0.0",
    updateType: "uptodate", status: "installed", security: { severity: "none", count: 0 },
    license: "MIT", weeklyDownloads: 2_400_000, popularity: 90,
    lastUpdated: "2024-10-19", releaseDate: "2024-10-19", riskLevel: "low", depCount: 8,
    isDev: true, deprecated: false,
    description: "Cybernetically enhanced web apps — a compiler-first UI framework.",
    maintainer: "Svelte core team", repo: "https://github.com/sveltejs/svelte", homepage: "https://svelte.dev",
    stars: 81_000, forks: 4_300, openIssues: 900, healthScore: 93,
    changelog: cl([["5.0.0", "2024-10-19", "feature", "Runes, snippets and a new reactivity model."]]),
    versionTimeline: tl([["4.2.0", "2023-08-08"], ["5.0.0-next", "2024-06-01"], ["5.0.0", "2024-10-19"]]),
  },
  {
    id: "requests", name: "requests", manager: "pip", installed: "2.31.0", latest: "2.32.3",
    updateType: "security", status: "outdated", security: { severity: "high", count: 1 },
    license: "Apache-2.0", weeklyDownloads: 118_000_000, popularity: 99,
    lastUpdated: "2024-05-29", releaseDate: "2023-05-22", riskLevel: "high", depCount: 5,
    isDev: false, deprecated: false,
    description: "Requests: HTTP for Humans™. Elegant and simple HTTP library for Python.",
    maintainer: "Python Software Foundation", repo: "https://github.com/psf/requests", homepage: "https://requests.readthedocs.io",
    stars: 52_000, forks: 9_300, openIssues: 230, healthScore: 90,
    changelog: cl([["2.32.3", "2024-05-29", "security", "Fixes CVE-2024-35195 (verify bypass on session reuse)."], ["2.31.0", "2023-05-22", "fix", "Proxy handling fixes."]]),
    versionTimeline: tl([["2.30.0", "2023-05-03"], ["2.31.0", "2023-05-22"], ["2.32.3", "2024-05-29"]]),
  },
  {
    id: "numpy", name: "numpy", manager: "pip", installed: "1.26.4", latest: "2.1.3",
    updateType: "major", status: "outdated", security: { severity: "none", count: 0 },
    license: "BSD-3-Clause", weeklyDownloads: 96_000_000, popularity: 98,
    lastUpdated: "2024-11-02", releaseDate: "2024-02-05", riskLevel: "medium", depCount: 0,
    isDev: false, deprecated: false,
    description: "The fundamental package for scientific computing with Python.",
    maintainer: "NumPy Developers", repo: "https://github.com/numpy/numpy", homepage: "https://numpy.org",
    stars: 28_000, forks: 10_100, openIssues: 2_100, healthScore: 92,
    changelog: cl([["2.1.3", "2024-11-02", "fix", "Windows build & type-stub fixes."], ["2.0.0", "2024-06-16", "breaking", "New API, cleaned up namespace."]]),
    versionTimeline: tl([["1.26.0", "2023-09-16"], ["1.26.4", "2024-02-05"], ["2.0.0", "2024-06-16"], ["2.1.3", "2024-11-02"]]),
  },
  {
    id: "pandas", name: "pandas", manager: "pip", installed: "2.2.2", latest: "2.2.3",
    updateType: "minor", status: "outdated", security: { severity: "none", count: 0 },
    license: "BSD-3-Clause", weeklyDownloads: 62_000_000, popularity: 97,
    lastUpdated: "2024-09-20", releaseDate: "2024-04-10", riskLevel: "low", depCount: 4,
    isDev: false, deprecated: false,
    description: "Powerful data structures for data analysis, time series, and statistics.",
    maintainer: "pandas dev team", repo: "https://github.com/pandas-dev/pandas", homepage: "https://pandas.pydata.org",
    stars: 44_000, forks: 18_000, openIssues: 3_600, healthScore: 89,
    changelog: cl([["2.2.3", "2024-09-20", "fix", "NumPy 2.0 compatibility fixes."], ["2.2.2", "2024-04-10", "fix", "Regression fixes."]]),
    versionTimeline: tl([["2.1.0", "2023-08-30"], ["2.2.2", "2024-04-10"], ["2.2.3", "2024-09-20"]]),
  },
  {
    id: "flask", name: "flask", manager: "pip", installed: "3.0.3", latest: "3.0.3",
    updateType: "uptodate", status: "installed", security: { severity: "none", count: 0 },
    license: "BSD-3-Clause", weeklyDownloads: 28_000_000, popularity: 94,
    lastUpdated: "2024-04-07", releaseDate: "2024-04-07", riskLevel: "low", depCount: 7,
    isDev: false, deprecated: false,
    description: "A lightweight WSGI web application framework for Python.",
    maintainer: "Pallets", repo: "https://github.com/pallets/flask", homepage: "https://flask.palletsprojects.com",
    stars: 67_000, forks: 16_200, openIssues: 12, healthScore: 91,
    changelog: cl([["3.0.3", "2024-04-07", "fix", "Fix static file handling edge case."]]),
    versionTimeline: tl([["3.0.0", "2023-09-30"], ["3.0.2", "2024-02-03"], ["3.0.3", "2024-04-07"]]),
  },
  {
    id: "django", name: "django", manager: "pip", installed: "4.2.11", latest: "5.1.4",
    updateType: "major", status: "outdated", security: { severity: "moderate", count: 1 },
    license: "BSD-3-Clause", weeklyDownloads: 12_000_000, popularity: 95,
    lastUpdated: "2024-12-04", releaseDate: "2024-03-04", riskLevel: "medium", depCount: 3,
    isDev: false, deprecated: false,
    description: "The web framework for perfectionists with deadlines.",
    maintainer: "Django Software Foundation", repo: "https://github.com/django/django", homepage: "https://www.djangoproject.com",
    stars: 79_000, forks: 31_000, openIssues: 170, healthScore: 90,
    changelog: cl([["5.1.4", "2024-12-04", "security", "Fixes potential DoS in strip_tags()."], ["4.2.11", "2024-03-04", "fix", "LTS bug fixes."]]),
    versionTimeline: tl([["4.2.0", "2023-04-03"], ["4.2.11", "2024-03-04"], ["5.0.0", "2023-12-04"], ["5.1.4", "2024-12-04"]]),
  },
  {
    id: "pillow", name: "pillow", manager: "pip", installed: "10.2.0", latest: "11.0.0",
    updateType: "major", status: "outdated", security: { severity: "high", count: 1 },
    license: "HPND", weeklyDownloads: 41_000_000, popularity: 93,
    lastUpdated: "2024-10-15", releaseDate: "2024-01-02", riskLevel: "high", depCount: 0,
    isDev: false, deprecated: false,
    description: "The friendly PIL fork — Python Imaging Library for image processing.",
    maintainer: "Jeffrey A. Clark & contributors", repo: "https://github.com/python-pillow/Pillow", homepage: "https://python-pillow.org",
    stars: 12_200, forks: 2_200, openIssues: 100, healthScore: 80,
    changelog: cl([["11.0.0", "2024-10-15", "security", "Fixes buffer overflow in image decoding."], ["10.2.0", "2024-01-02", "fix", "Various decoder fixes."]]),
    versionTimeline: tl([["10.0.0", "2023-07-01"], ["10.2.0", "2024-01-02"], ["11.0.0", "2024-10-15"]]),
  },
  {
    id: "serde", name: "serde", manager: "cargo", installed: "1.0.197", latest: "1.0.215",
    updateType: "minor", status: "outdated", security: { severity: "none", count: 0 },
    license: "MIT OR Apache-2.0", weeklyDownloads: 9_800_000, popularity: 96,
    lastUpdated: "2024-11-11", releaseDate: "2024-02-20", riskLevel: "low", depCount: 1,
    isDev: false, deprecated: false,
    description: "A generic serialization/deserialization framework for Rust.",
    maintainer: "David Tolnay", repo: "https://github.com/serde-rs/serde", homepage: "https://serde.rs",
    stars: 9_200, forks: 780, openIssues: 30, healthScore: 95,
    changelog: cl([["1.0.215", "2024-11-11", "feature", "Improved derive diagnostics."], ["1.0.197", "2024-02-20", "fix", "Edge-case fixes."]]),
    versionTimeline: tl([["1.0.190", "2023-10-23"], ["1.0.197", "2024-02-20"], ["1.0.215", "2024-11-11"]]),
  },
  {
    id: "tokio", name: "tokio", manager: "cargo", installed: "1.36.0", latest: "1.42.0",
    updateType: "minor", status: "outdated", security: { severity: "none", count: 0 },
    license: "MIT", weeklyDownloads: 7_100_000, popularity: 95,
    lastUpdated: "2024-12-03", releaseDate: "2024-02-08", riskLevel: "low", depCount: 9,
    isDev: false, deprecated: false,
    description: "An asynchronous runtime for Rust — reliable, fast, and scalable.",
    maintainer: "Tokio contributors", repo: "https://github.com/tokio-rs/tokio", homepage: "https://tokio.rs",
    stars: 27_000, forks: 2_400, openIssues: 260, healthScore: 94,
    changelog: cl([["1.42.0", "2024-12-03", "feature", "New runtime metrics and task hooks."], ["1.36.0", "2024-02-08", "fix", "Timer wheel fixes."]]),
    versionTimeline: tl([["1.35.0", "2023-12-08"], ["1.36.0", "2024-02-08"], ["1.42.0", "2024-12-03"]]),
  },
  {
    id: "clap", name: "clap", manager: "cargo", installed: "4.5.4", latest: "4.5.21",
    updateType: "minor", status: "outdated", security: { severity: "none", count: 0 },
    license: "MIT OR Apache-2.0", weeklyDownloads: 4_600_000, popularity: 92,
    lastUpdated: "2024-11-18", releaseDate: "2024-04-01", riskLevel: "low", depCount: 6,
    isDev: false, deprecated: false,
    description: "A full-featured, fast command line argument parser for Rust.",
    maintainer: "clap-rs", repo: "https://github.com/clap-rs/clap", homepage: "https://docs.rs/clap",
    stars: 14_000, forks: 1_100, openIssues: 180, healthScore: 93,
    changelog: cl([["4.5.21", "2024-11-18", "feature", "Better derive error messages."], ["4.5.4", "2024-04-01", "fix", "Help layout fixes."]]),
    versionTimeline: tl([["4.5.0", "2024-02-08"], ["4.5.4", "2024-04-01"], ["4.5.21", "2024-11-18"]]),
  },
  {
    id: "openssl-crate", name: "openssl", manager: "cargo", installed: "0.10.60", latest: "0.10.68",
    updateType: "security", status: "outdated", security: { severity: "critical", count: 1 },
    license: "Apache-2.0", weeklyDownloads: 3_900_000, popularity: 88,
    lastUpdated: "2024-11-20", releaseDate: "2023-12-04", riskLevel: "high", depCount: 4,
    isDev: false, deprecated: false,
    description: "Rust bindings for OpenSSL — TLS and cryptography primitives.",
    maintainer: "sfackler", repo: "https://github.com/sfackler/rust-openssl", homepage: "https://docs.rs/openssl",
    stars: 1_400, forks: 780, openIssues: 90, healthScore: 66,
    changelog: cl([["0.10.68", "2024-11-20", "security", "Addresses RUSTSEC advisory for memory-safety in X509 parsing."], ["0.10.60", "2023-12-04", "fix", "Build fixes."]]),
    versionTimeline: tl([["0.10.55", "2023-06-01"], ["0.10.60", "2023-12-04"], ["0.10.68", "2024-11-20"]]),
  },
  {
    id: "reqwest", name: "reqwest", manager: "cargo", installed: "0.12.4", latest: "0.12.9",
    updateType: "minor", status: "outdated", security: { severity: "none", count: 0 },
    license: "MIT OR Apache-2.0", weeklyDownloads: 3_100_000, popularity: 90,
    lastUpdated: "2024-11-01", releaseDate: "2024-04-20", riskLevel: "low", depCount: 14,
    isDev: false, deprecated: false,
    description: "An ergonomic, batteries-included HTTP client for Rust.",
    maintainer: "seanmonstar", repo: "https://github.com/seanmonstar/reqwest", homepage: "https://docs.rs/reqwest",
    stars: 10_100, forks: 1_100, openIssues: 190, healthScore: 90,
    changelog: cl([["0.12.9", "2024-11-01", "feature", "HTTP/3 improvements behind feature flag."], ["0.12.4", "2024-04-20", "fix", "Proxy fixes."]]),
    versionTimeline: tl([["0.12.0", "2024-03-01"], ["0.12.4", "2024-04-20"], ["0.12.9", "2024-11-01"]]),
  },
  {
    id: "git", name: "git", manager: "system", installed: "2.43.0", latest: "2.47.1",
    updateType: "minor", status: "outdated", security: { severity: "moderate", count: 1 },
    license: "GPL-2.0", weeklyDownloads: 0, popularity: 100,
    lastUpdated: "2024-11-25", releaseDate: "2023-11-20", riskLevel: "medium", depCount: 0,
    isDev: false, deprecated: false,
    description: "Distributed version control system. Installed via the system package manager.",
    maintainer: "Git project", repo: "https://github.com/git/git", homepage: "https://git-scm.com",
    stars: 52_000, forks: 25_000, openIssues: 0, healthScore: 97,
    changelog: cl([["2.47.1", "2024-11-25", "security", "Fixes credential-leak in git-credential."], ["2.43.0", "2023-11-20", "feature", "New options for git log."]]),
    versionTimeline: tl([["2.42.0", "2023-08-21"], ["2.43.0", "2023-11-20"], ["2.47.1", "2024-11-25"]]),
  },
  {
    id: "node", name: "node", manager: "system", installed: "20.11.0", latest: "22.11.0",
    updateType: "major", status: "outdated", security: { severity: "none", count: 0 },
    license: "MIT", weeklyDownloads: 0, popularity: 100,
    lastUpdated: "2024-10-29", releaseDate: "2024-01-09", riskLevel: "medium", depCount: 0,
    isDev: false, deprecated: false,
    description: "Node.js JavaScript runtime built on Chrome's V8 engine.",
    maintainer: "OpenJS Foundation", repo: "https://github.com/nodejs/node", homepage: "https://nodejs.org",
    stars: 108_000, forks: 30_000, openIssues: 1_800, healthScore: 95,
    changelog: cl([["22.11.0", "2024-10-29", "feature", "Node 22 LTS — require(esm), WebSocket client."], ["20.11.0", "2024-01-09", "fix", "LTS maintenance."]]),
    versionTimeline: tl([["20.9.0", "2023-10-24"], ["20.11.0", "2024-01-09"], ["22.0.0", "2024-04-24"], ["22.11.0", "2024-10-29"]]),
  },
  {
    id: "python", name: "python", manager: "system", installed: "3.12.4", latest: "3.13.1",
    updateType: "major", status: "outdated", security: { severity: "none", count: 0 },
    license: "PSF-2.0", weeklyDownloads: 0, popularity: 100,
    lastUpdated: "2024-12-03", releaseDate: "2024-06-06", riskLevel: "low", depCount: 0,
    isDev: false, deprecated: false,
    description: "The Python programming language interpreter, installed system-wide.",
    maintainer: "Python Software Foundation", repo: "https://github.com/python/cpython", homepage: "https://www.python.org",
    stars: 63_000, forks: 30_000, openIssues: 8_000, healthScore: 96,
    changelog: cl([["3.13.1", "2024-12-03", "feature", "Free-threaded build & JIT improvements."], ["3.12.4", "2024-06-06", "fix", "Maintenance fixes."]]),
    versionTimeline: tl([["3.12.0", "2023-10-02"], ["3.12.4", "2024-06-06"], ["3.13.0", "2024-10-07"], ["3.13.1", "2024-12-03"]]),
  },
  {
    id: "docker", name: "docker", manager: "system", installed: "27.3.1", latest: "27.3.1",
    updateType: "uptodate", status: "installed", security: { severity: "none", count: 0 },
    license: "Apache-2.0", weeklyDownloads: 0, popularity: 99,
    lastUpdated: "2024-09-20", releaseDate: "2024-09-20", riskLevel: "low", depCount: 0,
    isDev: false, deprecated: false,
    description: "Docker Engine — build, ship, and run containers.",
    maintainer: "Docker Inc.", repo: "https://github.com/moby/moby", homepage: "https://www.docker.com",
    stars: 68_000, forks: 18_600, openIssues: 4_000, healthScore: 92,
    changelog: cl([["27.3.1", "2024-09-20", "fix", "containerd image store fixes."]]),
    versionTimeline: tl([["27.0.0", "2024-06-25"], ["27.2.0", "2024-08-27"], ["27.3.1", "2024-09-20"]]),
  },
  {
    id: "webpack", name: "webpack", manager: "npm", installed: "4.46.0", latest: "5.96.1",
    updateType: "deprecated", status: "deprecated", security: { severity: "moderate", count: 2 },
    license: "MIT", weeklyDownloads: 26_000_000, popularity: 82,
    lastUpdated: "2024-11-04", releaseDate: "2020-09-18", riskLevel: "high", depCount: 24,
    isDev: true, deprecated: true,
    description: "Module bundler. v4 is end-of-life — migrate to webpack 5 or a modern bundler.",
    maintainer: "webpack team", repo: "https://github.com/webpack/webpack", homepage: "https://webpack.js.org",
    stars: 64_000, forks: 8_800, openIssues: 250, healthScore: 55,
    changelog: cl([["5.96.1", "2024-11-04", "feature", "Performance and caching improvements."], ["4.46.0", "2020-09-18", "security", "Final v4 line release; now unsupported."]]),
    versionTimeline: tl([["4.44.0", "2020-07-08"], ["4.46.0", "2020-09-18"], ["5.0.0", "2020-10-10"], ["5.96.1", "2024-11-04"]]),
  },
];

// ------------------------------------------------------------------
// Derived dashboard stats — kept internally consistent with PACKAGES.
// ------------------------------------------------------------------
export interface DashboardStats {
  total: number;
  upToDate: number;
  outdated: number;
  major: number;
  minor: number;
  security: number;
  deprecated: number;
  lastScan: string;
  managers: Record<Manager, number>;
  primaryManager: Manager;
  healthScore: number;
  updateBreakdown: { label: string; value: number; color: string }[];
  managerBreakdown: { label: Manager; value: number }[];
}

export function computeStats(pkgs: Pkg[] = PACKAGES): DashboardStats {
  const by = (t: UpdateType) => pkgs.filter((p) => p.updateType === t).length;
  const managers: Record<Manager, number> = { npm: 0, pip: 0, cargo: 0, system: 0, mise: 0, distro: 0 };
  for (const p of pkgs) managers[p.manager]++;
  const primaryManager = (Object.entries(managers).sort((a, b) => b[1] - a[1])[0]?.[0] ?? "npm") as Manager;
  const upToDate = by("uptodate");
  const security = pkgs.filter((p) => p.security.count > 0).length;
  const deprecated = by("deprecated");
  const health = pkgs.length ? Math.round(pkgs.reduce((s, p) => s + p.healthScore, 0) / pkgs.length) : 0;

  return {
    total: pkgs.length,
    upToDate,
    outdated: pkgs.filter((p) => p.status !== "installed").length,
    major: by("major"),
    minor: by("minor"),
    security,
    deprecated,
    lastScan: "2026-07-27T09:14:00Z",
    managers,
    primaryManager,
    healthScore: health,
    updateBreakdown: [
      { label: "Up to date", value: upToDate, color: "var(--ok)" },
      { label: "Minor", value: by("minor"), color: "var(--warn)" },
      { label: "Major", value: by("major"), color: "var(--major)" },
      { label: "Security", value: security, color: "var(--danger)" },
      { label: "Deprecated", value: deprecated, color: "var(--deprecated)" },
    ],
    managerBreakdown: (Object.entries(managers) as [Manager, number][])
      .map(([label, value]) => ({ label, value })),
  };
}

// Formatting helpers used across the UI
export function fmtNum(n: number): string {
  if (n >= 1_000_000) return (n / 1_000_000).toFixed(n % 1_000_000 === 0 ? 0 : 1) + "M";
  if (n >= 1_000) return (n / 1_000).toFixed(n % 1_000 === 0 ? 0 : 1) + "k";
  return String(n);
}

export function fmtDate(iso: string): string {
  return new Date(iso).toLocaleDateString("en-US", { year: "numeric", month: "short", day: "numeric" });
}

export function relTime(iso: string): string {
  const d = new Date(iso).getTime();
  const days = Math.round((Date.now() - d) / 86_400_000);
  if (days < 1) return "today";
  if (days < 30) return `${days}d ago`;
  if (days < 365) return `${Math.round(days / 30)}mo ago`;
  return `${Math.round(days / 365)}y ago`;
}

export const UPDATE_META: Record<UpdateType, { label: string; color: string; badge: string; dot: string }> = {
  uptodate:   { label: "Up to date", color: "var(--ok)",         badge: "badge-ok",         dot: "🟢" },
  minor:      { label: "Minor",      color: "var(--warn)",       badge: "badge-warn",       dot: "🟡" },
  major:      { label: "Major",      color: "var(--major)",      badge: "badge-major",      dot: "🟠" },
  security:   { label: "Security",   color: "var(--danger)",     badge: "badge-danger",     dot: "🔴" },
  deprecated: { label: "Deprecated", color: "var(--deprecated)", badge: "badge-deprecated", dot: "⚫" },
};

export const MANAGER_META: Record<Manager, { label: string; color: string; glyph: string }> = {
  npm:    { label: "npm",    color: "#cb3837", glyph: "npm" },
  pip:    { label: "pip",    color: "#3776ab", glyph: "py" },
  cargo:  { label: "cargo",  color: "#dea584", glyph: "rs" },
  system: { label: "system", color: "#6b7280", glyph: "sys" },
  mise:   { label: "mise",   color: "#7c6cff", glyph: "mise" },
  distro: { label: "distro", color: "#6b7280", glyph: "os" },
};
