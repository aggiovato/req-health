#!/usr/bin/env node
/**
 * Opens a release PR (`task release:patch|minor|major`): from an up-to-date, clean main, bumps the
 * workspace version (Cargo.toml, Cargo.lock, package.json), turns CHANGELOG.md's Unreleased section
 * into the version with today's date, commits `chore(release): vX.Y.Z` on release/vX.Y.Z, pushes
 * it and opens the PR. Merging it is the release: CI on main tags the commit and publishes it.
 *   node scripts/release.mjs <patch|minor|major>
 */
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { REPO, bumpVersion, readVersion, writeVersion } from './version.mjs';

const run = (command, args) => execFileSync(command, args, { encoding: 'utf8' }).trim();
const fail = (message) => {
  console.error(message);
  process.exit(1);
};

const bump = process.argv[2];
if (!['patch', 'minor', 'major'].includes(bump))
  fail('Usage: node scripts/release.mjs <patch|minor|major>');

// Guard: a release starts from main exactly as origin has it, with nothing uncommitted.
if (run('git', ['branch', '--show-current']) !== 'main') fail('Release from main.');
if (run('git', ['status', '--porcelain'])) fail('The working tree is not clean.');
run('git', ['fetch', 'origin', 'main']);
if (run('git', ['rev-parse', 'HEAD']) !== run('git', ['rev-parse', 'origin/main'])) {
  fail('main is not at origin/main: pull first.');
}

// Version: Cargo.toml is the source; Cargo.lock and package.json follow it.
const cargoToml = readFileSync('Cargo.toml', 'utf8');
const version = bumpVersion(readVersion(cargoToml), bump);
const tag = `v${version}`;
if (run('git', ['ls-remote', '--heads', 'origin', `release/${tag}`])) {
  fail(`release/${tag} already exists on origin: merge or close its PR first.`);
}
writeFileSync('Cargo.toml', writeVersion(cargoToml, version));
run('cargo', ['update', '--workspace']);
const pkg = JSON.parse(readFileSync('package.json', 'utf8'));
writeFileSync('package.json', `${JSON.stringify({ ...pkg, version }, null, 2)}\n`);

// CHANGELOG: Unreleased becomes the version; a fresh Unreleased opens above it.
const changelog = readFileSync('CHANGELOG.md', 'utf8');
const heading = '## [Unreleased]';
const start = changelog.indexOf(heading);
if (start < 0) fail(`CHANGELOG.md has no "${heading}" section.`);
const next = changelog.indexOf('\n## [', start + heading.length);
const linkRefs = changelog.indexOf('\n[Unreleased]:', start);
const ends = [next, linkRefs].filter((index) => index >= 0);
const notes = changelog.slice(start + heading.length, ends.length ? Math.min(...ends) : undefined);
if (!notes.trim())
  fail(`Nothing under "${heading}" in CHANGELOG.md: write the release notes first.`);

const previous = /^\[Unreleased\]: .*compare\/(v[\d.]+)\.\.\.HEAD$/m.exec(changelog)?.[1];
// Local calendar date (YYYY-MM-DD), the day the release is cut where it is cut.
const date = new Date().toLocaleDateString('sv-SE');
const links =
  `[Unreleased]: ${REPO}/compare/${tag}...HEAD\n` +
  `[${version}]: ${previous ? `${REPO}/compare/${previous}...${tag}` : `${REPO}/releases/tag/${tag}`}`;
let updated = changelog.replace(heading, `${heading}\n\n## [${version}] - ${date}`);
updated = /^\[Unreleased\]: .*$/m.test(updated)
  ? updated.replace(/^\[Unreleased\]: .*$/m, links)
  : `${updated.trimEnd()}\n\n${links}\n`;
writeFileSync('CHANGELOG.md', updated);

run('git', ['switch', '-c', `release/${tag}`]);
run('git', ['add', 'Cargo.toml', 'Cargo.lock', 'package.json', 'CHANGELOG.md']);
run('git', ['commit', '-m', `chore(release): ${tag}`]);
run('git', ['push', '-u', 'origin', `release/${tag}`]);
console.log(
  run('gh', [
    'pr',
    'create',
    '--base',
    'main',
    '--head',
    `release/${tag}`,
    '--title',
    `chore(release): ${tag}`,
    '--body',
    `Release ${tag}: the version and its CHANGELOG section. Merging it tags ${tag} on main, publishes the GitHub release and tells the portfolio.`,
  ]),
);
