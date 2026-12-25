def teardown
  do_something
  travel_back
  ^^^^^^^^^^^ Rails/RedundantTravelBack: Redundant `travel_back` detected.
end

after do
  do_something
  travel_back
  ^^^^^^^^^^^ Rails/RedundantTravelBack: Redundant `travel_back` detected.
end

class MyTest
  def teardown
    travel_back
    ^^^^^^^^^^^ Rails/RedundantTravelBack: Redundant `travel_back` detected.
  end

  after(:each) do
    travel_back
    ^^^^^^^^^^^ Rails/RedundantTravelBack: Redundant `travel_back` detected.
  end
end
