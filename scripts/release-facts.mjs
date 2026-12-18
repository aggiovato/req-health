#!/usr/bin/env node
/**
 * In CI on main, once checks pass: whether main holds a version not released yet (a release PR
 * was just merged). Prints `release`, `version` and `tag` for $GITHUB_OUTPUT and writes that
 * version's notes from CHANGELOG.md to the path given, for the GitHub release.
 *   node scripts/release-facts.mjs <notes-file>
 */
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { readVersion, releaseNotes } from './version.mjs';

const [notesFile] = process.argv.slice(2);
if (!notesFile) {
  console.error('Usage: node scripts/release-facts.mjs <notes-file>');
  process.exit(1);
}

const version = readVersion();
const tag = `v${version}`;
const tagged = execFileSync('git', ['tag', '--list', tag], { encoding: 'utf8' }).trim() !== '';
// 0.0.0 is the version before the first release: nothing to publish.
const release = version !== '0.0.0' && !tagged;
if (release) writeFileSync(notesFile, releaseNotes(readFileSync('CHANGELOG.md', 'utf8'), version));
console.log(`release=${release}\nversion=${version}\ntag=${tag}`);
