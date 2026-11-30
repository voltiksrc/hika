SELECT packages.name
FROM files
JOIN packages ON packages.id = files.package_id
WHERE files.path = ?1;
