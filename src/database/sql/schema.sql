CREATE TABLE IF NOT EXISTS packages (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    version TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS files (
    id INTEGER PRIMARY KEY,
    package_id INTEGER NOT NULL,
    path TEXT NOT NULL UNIQUE,

    FOREIGN KEY (package_id)
        REFERENCES packages(id)
        ON DELETE CASCADE
);
