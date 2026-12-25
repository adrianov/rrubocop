execute(<<~SQL.squish, "Post Load")
  SELECT 1
SQL

<<~SQL
  -- single line comment
  SELECT 1
SQL

execute(<<~SQL, "Post Load")
  SELECT * FROM posts -- keep newlines for this comment
SQL

<<~EOS
  SELECT 1
EOS

query = <<~SQL.squish
  SELECT 1
SQL

<<~SQL
  SELECT * FROM [posts] WHERE id = 1 -- bracket marker only
SQL
