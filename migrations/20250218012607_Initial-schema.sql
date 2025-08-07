CREATE TABLE IF NOT EXISTS "repositories" (
  "id" INTEGER PRIMARY KEY,
  "name" TEXT NOT NULL,
  "description" TEXT NOT NULL,
  "url_prefix" TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS "snapshot" (
    "id" INT PRIMARY KEY,
    "repository_id" INT NOT NULL,
    "created_at" TIMESTAMP NOT NULL,
    FOREIGN KEY (repository_id) REFERENCES repositories(id)
);

CREATE TABLE IF NOT EXISTS "snapshot_content" (
    "id" INT PRIMARY KEY,
    "snapshot_id" INT NOT NULL,
    "path" TEXT NOT NULL,
    "size" INT NOT NULL,
    "digest" BLOB NOT NULL,
    FOREIGN KEY (snapshot_id) REFERENCES snapshot(id)
);