return if foo&.empty?
          ^^^^^^^^^^^ Lint/SafeNavigationWithEmpty: Avoid calling `empty?` with the safe navigation operator in conditionals.
return unless foo&.empty?
              ^^^^^^^^^^^ Lint/SafeNavigationWithEmpty: Avoid calling `empty?` with the safe navigation operator in conditionals.
if bar&.empty?
   ^^^^^^^^^^ Lint/SafeNavigationWithEmpty: Avoid calling `empty?` with the safe navigation operator in conditionals.
  1
end
