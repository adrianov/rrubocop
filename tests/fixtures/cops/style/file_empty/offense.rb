File.zero?('path/to/file')
# rrubocop-expect: 1:0 Style/FileEmpty: Use `File.empty?('path/to/file')` instead.
File.size('path/to/file') == 0
# rrubocop-expect: 2:0 Style/FileEmpty: Use `File.empty?('path/to/file')` instead.
