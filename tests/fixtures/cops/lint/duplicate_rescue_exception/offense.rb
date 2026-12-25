begin
  x
rescue A, B
  y
rescue A
       ^ Lint/DuplicateRescueException: Duplicate `rescue` exception detected.
  z
end
begin
  x
rescue C, C
          ^ Lint/DuplicateRescueException: Duplicate `rescue` exception detected.
  y
end
