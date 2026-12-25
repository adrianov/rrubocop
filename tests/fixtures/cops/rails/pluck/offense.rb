Post.published.map { |post| post[:title] }
               ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/Pluck: Prefer `pluck(:title)` over `map { |post| post[:title] }`.
[{ a: :b, c: :d }].collect { |el| el[:a] }
                   ^^^^^^^^^^^^^^^^^^^^^^^ Rails/Pluck: Prefer `pluck(:a)` over `collect { |el| el[:a] }`.
users.map { _1[:k] }
      ^^^^^^^^^^^^^^ Rails/Pluck: Prefer `pluck(:k)` over `map { _1[:k] }`.
users.collect { |u| u['key'] }
      ^^^^^^^^^^^^^^^^^^^^^^^^ Rails/Pluck: Prefer `pluck('key')` over `collect { |u| u['key'] }`.
users.map do |u| u[:k] end
      ^^^^^^^^^^^^^^^^^^^^ Rails/Pluck: Prefer `pluck(:k)` over `map do |u| u[:k] end`.
