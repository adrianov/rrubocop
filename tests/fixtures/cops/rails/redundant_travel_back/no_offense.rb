def teardown
  do_something
end

after do
  do_something
end

travel_back

def setup
  travel_back
  do_something
end

around do
  travel_back
end

def teardown_full
  travel_back
end

setup do
  travel_back
end
