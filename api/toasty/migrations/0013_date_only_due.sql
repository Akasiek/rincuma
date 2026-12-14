ALTER TABLE "tasks" ADD COLUMN "due_sort_at" TIMESTAMPTZ(6);
ALTER TABLE "tasks" ADD COLUMN "due_on" DATE;
CREATE INDEX "index_tasks_by_due_sort_at" ON "tasks" ("due_sort_at");
-- Hand-written: timed Tasks sort by their due moment.
UPDATE "tasks" SET "due_sort_at" = "due_at";
