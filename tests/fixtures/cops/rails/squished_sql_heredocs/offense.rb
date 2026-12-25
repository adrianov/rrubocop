execute(<<~SQL, "Post Load")
        ^^^^^^ Rails/SquishedSQLHeredocs: Use `<<~SQL.squish` instead of `<<~SQL`.
  SELECT * FROM posts
    WHERE post_id = 1
SQL

result = <<-"SQL"
         ^^^^^^^ Rails/SquishedSQLHeredocs: Use `<<-"SQL".squish` instead of `<<-"SQL"`.
  SELECT 1
SQL

update_sql = <<~SQL
             ^^^^^^ Rails/SquishedSQLHeredocs: Use `<<~SQL.squish` instead of `<<~SQL`.
  UPDATE posts
    SET active = true
SQL
