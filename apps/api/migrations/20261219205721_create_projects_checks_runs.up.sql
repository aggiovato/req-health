-- Projects, checks and runs (spec §10). Timestamps are timestamptz (UTC). Ids are UUID v7, made by
-- the API, so they sort by creation time. Rules, run definitions and rule results are JSONB in the
-- contract's format, validated by the API on the way in and out (spec §10.1).

CREATE TABLE projects (
    id          uuid        PRIMARY KEY,
    name        text        NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
    description text,
    archived    boolean     NOT NULL DEFAULT false,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE checks (
    id          uuid        PRIMARY KEY,
    project_id  uuid        NOT NULL REFERENCES projects (id) ON DELETE RESTRICT,
    name        text        NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
    description text,
    method      text        NOT NULL CHECK (method IN ('GET', 'HEAD')),
    url         text        NOT NULL,
    assertions  jsonb       NOT NULL CHECK (jsonb_typeof(assertions) = 'array'),
    enabled     boolean     NOT NULL DEFAULT true,
    -- Grows when the method, the URL or the rules change; runs record the one they used.
    revision    integer     NOT NULL DEFAULT 1 CHECK (revision >= 1),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX checks_project_id_idx ON checks (project_id, id);

CREATE TABLE check_runs (
    id             uuid        PRIMARY KEY,
    check_id       uuid        NOT NULL REFERENCES checks (id) ON DELETE RESTRICT,
    check_revision integer     NOT NULL,
    -- The method, URL and rules this run executed, so editing the check never rewrites history.
    definition     jsonb       NOT NULL,
    trigger        text        NOT NULL CHECK (trigger IN ('manual')),
    status         text        NOT NULL CHECK (status IN ('queued', 'running', 'completed', 'interrupted')),
    requested_at   timestamptz NOT NULL DEFAULT now(),
    started_at     timestamptz,
    finished_at    timestamptz,
    -- Present exactly when the run completed: no outcome before completion (spec §10.3).
    outcome        text        CHECK (outcome IN ('passed', 'failed', 'error')),
    warnings       integer     CHECK (warnings >= 0),
    -- Any status a server may send (the http crate accepts 100–999), not only the registered ones.
    http_status    integer     CHECK (http_status BETWEEN 100 AND 999),
    duration_us    bigint      CHECK (duration_us >= 0),
    failure_kind   text        CHECK (failure_kind IN ('timeout', 'dns', 'connection', 'tls', 'body_too_large', 'other')),
    failure_detail text,
    results        jsonb,
    CONSTRAINT outcome_only_when_completed CHECK (
        (status = 'completed') = (outcome IS NOT NULL)
        AND (outcome IS NULL) = (warnings IS NULL)
        AND (outcome IS NULL) = (duration_us IS NULL)
        AND (outcome IS NULL) = (results IS NULL)
    ),
    -- A transport failure is exactly an `error` outcome, and it never comes with a status code.
    CONSTRAINT failure_only_on_error CHECK (
        (outcome = 'error') = (failure_kind IS NOT NULL)
        AND (failure_kind IS NULL) = (failure_detail IS NULL)
        AND NOT (failure_kind IS NOT NULL AND http_status IS NOT NULL)
    )
);

-- History pages: newest first within a check (UUID v7 sorts by creation time).
CREATE INDEX check_runs_check_id_idx ON check_runs (check_id, id DESC);

-- At most one active run per check (spec §11.3): a second request is refused, not queued.
CREATE UNIQUE INDEX check_runs_one_active_per_check ON check_runs (check_id)
    WHERE status IN ('queued', 'running');
