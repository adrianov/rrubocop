proc { do_something }
Proc.new { do_something }
lambda { do_something }
lambda do
  do_something
end
lambda(&:sym)
lambda
lambda()
other_lambda(&:x)
lambda_map(&:sym)
f(lambda { 1 })
def lambda(*args)
  args
end
