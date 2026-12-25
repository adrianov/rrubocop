# frozen_string_literal: true

list.select { |item| item =~ /regexp/ }
^ Style/SelectByRegexp: Prefer `grep` to `select` with a regexp match.
list.reject { |item| item =~ /regexp/ }
^ Style/SelectByRegexp: Prefer `grep_v` to `reject` with a regexp match.
list.select { |item| item.match?(/regexp/) }
^ Style/SelectByRegexp: Prefer `grep` to `select` with a regexp match.
list.select { |item| /regexp/.match?(item) }
^ Style/SelectByRegexp: Prefer `grep` to `select` with a regexp match.
list.filter { |item| item =~ /regexp/ }
^ Style/SelectByRegexp: Prefer `grep` to `filter` with a regexp match.
list.find_all { |item| item =~ /regexp/ }
^ Style/SelectByRegexp: Prefer `grep` to `find_all` with a regexp match.
list.reject { |item| item !~ /regexp/ }
^ Style/SelectByRegexp: Prefer `grep` to `reject` with a regexp match.
list.select { _1 =~ /regexp/ }
^ Style/SelectByRegexp: Prefer `grep` to `select` with a regexp match.
list.select { it =~ /regexp/ }
^ Style/SelectByRegexp: Prefer `grep` to `select` with a regexp match.
