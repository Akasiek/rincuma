-- Hand-written: merges Projects and Tags whose names differ only in case or
-- surrounding whitespace into the oldest record, then enforces unique names.
-- The expression indexes are not part of the Toasty schema snapshot.

CREATE TEMP TABLE "project_merges" ON COMMIT DROP AS
SELECT "duplicate"."id" AS "duplicate_id", "kept"."kept_id"
FROM "projects" AS "duplicate"
JOIN (
    SELECT "owner_id", lower(btrim("name")) AS "name_key", min("id") AS "kept_id"
    FROM "projects"
    GROUP BY "owner_id", lower(btrim("name"))
) AS "kept"
    ON "kept"."owner_id" = "duplicate"."owner_id"
    AND "kept"."name_key" = lower(btrim("duplicate"."name"))
WHERE "duplicate"."id" <> "kept"."kept_id";

UPDATE "projects"
SET "archived_at" = NULL
WHERE "id" IN (
    SELECT "merges"."kept_id"
    FROM "project_merges" AS "merges"
    JOIN "projects" AS "duplicate" ON "duplicate"."id" = "merges"."duplicate_id"
    WHERE "duplicate"."archived_at" IS NULL
);

UPDATE "tasks"
SET "project_id" = "merges"."kept_id"
FROM "project_merges" AS "merges"
WHERE "tasks"."project_id" = "merges"."duplicate_id";

UPDATE "navigation_preferences"
SET "default_view" = 'project:' || "merges"."kept_id"
FROM "project_merges" AS "merges"
WHERE "navigation_preferences"."default_view" = 'project:' || "merges"."duplicate_id";

DELETE FROM "projects" WHERE "id" IN (SELECT "duplicate_id" FROM "project_merges");

CREATE UNIQUE INDEX "unique_projects_by_owner_id_and_name"
    ON "projects" ("owner_id", lower(btrim("name")));

CREATE TEMP TABLE "tag_merges" ON COMMIT DROP AS
SELECT "duplicate"."id" AS "duplicate_id", "kept"."kept_id"
FROM "tags" AS "duplicate"
JOIN (
    SELECT "owner_id", lower(btrim("name")) AS "name_key", min("id") AS "kept_id"
    FROM "tags"
    GROUP BY "owner_id", lower(btrim("name"))
) AS "kept"
    ON "kept"."owner_id" = "duplicate"."owner_id"
    AND "kept"."name_key" = lower(btrim("duplicate"."name"))
WHERE "duplicate"."id" <> "kept"."kept_id";

INSERT INTO "task_tags" ("task_id", "tag_id")
SELECT DISTINCT "task_tags"."task_id", "merges"."kept_id"
FROM "task_tags"
JOIN "tag_merges" AS "merges" ON "merges"."duplicate_id" = "task_tags"."tag_id"
ON CONFLICT DO NOTHING;

DELETE FROM "task_tags" WHERE "tag_id" IN (SELECT "duplicate_id" FROM "tag_merges");

UPDATE "navigation_preferences"
SET "default_view" = 'tag:' || "merges"."kept_id"
FROM "tag_merges" AS "merges"
WHERE "navigation_preferences"."default_view" = 'tag:' || "merges"."duplicate_id";

DELETE FROM "tags" WHERE "id" IN (SELECT "duplicate_id" FROM "tag_merges");

CREATE UNIQUE INDEX "unique_tags_by_owner_id_and_name"
    ON "tags" ("owner_id", lower(btrim("name")));
