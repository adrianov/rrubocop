CamelCaseConst&.do_something
              ^^ Lint/RedundantSafeNavigation: Redundant safe navigation detected, use `.` instead.
do_something if attrs&.respond_to?(:[])
                     ^^ Lint/RedundantSafeNavigation: Redundant safe navigation detected, use `.` instead.
while node&.is_a?(BeginNode)
          ^^ Lint/RedundantSafeNavigation: Redundant safe navigation detected, use `.` instead.
  x = 1
end
self&.foo
    ^^ Lint/RedundantSafeNavigation: Redundant safe navigation detected, use `.` instead.
"str"&.upcase
     ^^ Lint/RedundantSafeNavigation: Redundant safe navigation detected, use `.` instead.
1&.to_s
 ^^ Lint/RedundantSafeNavigation: Redundant safe navigation detected, use `.` instead.
foo&.to_i || 0
   ^^ Lint/RedundantSafeNavigation: Redundant safe navigation with default literal detected.
foo&.to_h { |k, v| [k, v] } || {}
   ^^ Lint/RedundantSafeNavigation: Redundant safe navigation with default literal detected.
!attrs&.present?
      ^^ Lint/RedundantSafeNavigation: Redundant safe navigation detected, use `.` instead.
