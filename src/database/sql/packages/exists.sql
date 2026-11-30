SELECT EXISTS (
    SELECT 1
    FROM packages
    WHERE name = ?1
);
