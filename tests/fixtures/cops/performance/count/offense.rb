[1, 2, 3].select { |e| e > 2 }.size
          ^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `select...size`.

[1, 2, 3].reject { |e| e > 2 }.size
          ^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `reject...size`.

[1, 2, 3].select { |e| e > 2 }.length
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `select...length`.

[1, 2, 3].reject { |e| e > 2 }.length
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `reject...length`.

[1, 2, 3].filter { |e| e > 2 }.count
          ^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `filter...count`.

[1, 2, 3].find_all { |e| e > 2 }.size
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `find_all...size`.

array.select(&:value).count
      ^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `select...count`.

array.reject(&:value).size
      ^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `reject...size`.

array&.select { |e| e > 2 }&.count
       ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Count: Use `count` instead of `select...count`.
