SELECT files.path
FROM files
JOIN packages ON packages.id = files.package_id
WHERE packages.name = ?1
ORDER BY files.path;
