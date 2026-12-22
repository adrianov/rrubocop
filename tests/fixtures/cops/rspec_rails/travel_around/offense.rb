around do |example|
  freeze_time do
  ^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end

around do |example|
  freeze_time(&example)
  ^^^^^^^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
end

around(:each) do |example|
  freeze_time do
  ^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end

around do |example|
  foo

  freeze_time do
  ^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end

around do |example|
  foo

  freeze_time(&example)
  ^^^^^^^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
end

around do |example|
  travel(duration) do
  ^^^^^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end

around do |example|
  travel_to(time) do
  ^^^^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end

around do |spec|
  travel_to('2021-06-02 18:25'.in_time_zone) { spec.run }
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
end

around { |example| freeze_time { example.run } }
                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.

around do |example|
  helper.freeze_time(&example)
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
end

RSpec.around do |example|
  freeze_time do
  ^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end

around do |example|
  around do |inner|
    freeze_time do
    ^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
      inner.run
    end
  end
  example.run
end

around do |example|
  travel 1.day do
  ^^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end

around :each do |example|
  freeze_time do
  ^^^^^^^^^^^^^^ RSpecRails/TravelAround: Prefer to travel in `before` rather than `around`.
    example.run
  end
end
