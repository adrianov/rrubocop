path = '/dev/null'
       ^^^^^^^^^^^ Style/FileNull: Use `File::NULL` instead of `/dev/null`.
log = 'NUL:'
      ^^^^^^ Style/FileNull: Use `File::NULL` instead of `NUL:`.
log = 'NUL'
      ^^^^^ Style/FileNull: Use `File::NULL` instead of `NUL`.
File.open('/dev/null', 'w')
          ^^^^^^^^^^^ Style/FileNull: Use `File::NULL` instead of `/dev/null`.
