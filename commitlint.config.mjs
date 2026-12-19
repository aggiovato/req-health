/**
 * Commit messages: Conventional Commits, header only (`type(scope): summary`), as CLAUDE.md
 * requires. Checked by `.husky/commit-msg` and, for every commit of a PR, by CI. Merge and revert
 * commits from git are ignored, and so are Dependabot's (they carry a body and a sign-off it
 * cannot drop; its PRs are squash-merged with a header-only message).
 */
export default {
  extends: ['@commitlint/config-conventional'],
  ignores: [(message) => /^Signed-off-by: dependabot\[bot\]/m.test(message)],
  rules: {
    'type-enum': [
      2,
      'always',
      ['feat', 'fix', 'refactor', 'test', 'docs', 'chore', 'ci', 'build', 'perf'],
    ],
    'scope-enum': [
      2,
      'always',
      [
        'api',
        'web',
        'domain',
        'contracts',
        'db',
        'runner',
        'cli',
        'scheduler',
        'events',
        'ui',
        'tooling',
        'deps',
        'release',
      ],
    ],
    'subject-case': [2, 'always', 'lower-case'],
    'subject-full-stop': [2, 'never', '.'],
    'scope-case': [2, 'always', 'lower-case'],
    'header-max-length': [2, 'always', 100],
    // Header only: no body and no footer, so no `Co-Authored-By` or other trailers either.
    'body-empty': [2, 'always'],
    'footer-empty': [2, 'always'],
    'trailer-exists': [0],
  },
};
