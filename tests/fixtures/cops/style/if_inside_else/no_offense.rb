if a
  blah
elsif b
  foo
else
  bar
end

if a
  blah
else
  bar
end

# else with if-modifier plus another statement is not elsif-able.
if response.success?
  ok
else
  report_error if report_error?
  no_products
end
