/**
 * Pre-commit checks on staged files only (run by `.husky/pre-commit`); `task check` still checks
 * the whole project and clippy runs there and in CI (too slow for every commit).
 * Rust in the web crate goes through leptosfmt first (the markup inside `view!`), then rustfmt.
 */
const quote = (files) => files.map((file) => JSON.stringify(file)).join(' ');

export default {
  '*.{md,yml,yaml,json,css,html,mjs,js}': 'prettier --write --ignore-unknown',
  '*.rs': (files) => {
    const web = files.filter((file) => file.includes('/apps/web/'));
    return [
      ...(web.length ? [`leptosfmt --quiet ${quote(web)}`] : []),
      `rustfmt --edition 2024 ${quote(files)}`,
    ];
  },
  '*.toml': 'taplo fmt',
};
