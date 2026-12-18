/**
 * The one version of ReqHealth: `version` under `[workspace.package]` in Cargo.toml (every crate
 * inherits it). package.json mirrors it for the Node tooling. Shared by release.mjs and
 * release-facts.mjs.
 */
import { readFileSync } from 'node:fs';

export const REPO = 'https://github.com/aggiovato/req-health';

const WORKSPACE_VERSION = /(\[workspace\.package\][^[]*?\nversion = ")(\d+\.\d+\.\d+)(")/;

/** The workspace version in Cargo.toml text. */
export function readVersion(cargoToml = readFileSync('Cargo.toml', 'utf8')) {
  const match = WORKSPACE_VERSION.exec(cargoToml);
  if (!match) throw new Error('Cargo.toml has no `version = "x.y.z"` under [workspace.package].');
  return match[2];
}

/** Cargo.toml text with the workspace version replaced. */
export function writeVersion(cargoToml, version) {
  return cargoToml.replace(WORKSPACE_VERSION, `$1${version}$3`);
}

/** The next SemVer for a bump: patch, minor or major. */
export function bumpVersion(version, bump) {
  const [major, minor, patch] = version.split('.').map(Number);
  if (bump === 'major') return `${major + 1}.0.0`;
  if (bump === 'minor') return `${major}.${minor + 1}.0`;
  if (bump === 'patch') return `${major}.${minor}.${patch + 1}`;
  throw new Error(`Unknown bump "${bump}": use patch, minor or major.`);
}

/** The body of one version's section in CHANGELOG.md text (without its heading). */
export function releaseNotes(changelog, version) {
  const heading = `## [${version}]`;
  const start = changelog.indexOf(heading);
  if (start < 0) throw new Error(`CHANGELOG.md has no "${heading}" section.`);
  const bodyStart = changelog.indexOf('\n', start) + 1;
  const next = changelog.indexOf('\n## [', bodyStart);
  const linkRefs = changelog.indexOf('\n[Unreleased]:', bodyStart);
  const ends = [next, linkRefs].filter((index) => index >= 0);
  return `${changelog.slice(bodyStart, ends.length ? Math.min(...ends) : undefined).trim()}\n`;
}
