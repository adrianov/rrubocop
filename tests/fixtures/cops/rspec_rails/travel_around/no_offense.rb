before { freeze_time }

around(:all) do |example|
  freeze_time do
    example.run
  end
end

around(:suite) do |example|
  freeze_time do
    example.run
  end
end

around do |example|
  freeze_time do
    do_some_preparation
    example.run
  end
end

examples.each do |example|
  freeze_time(&example)
end

around do |example|
  freeze_time { _1.run }
end

around { freeze_time { _1.run } }

around { freeze_time { it.run } }

around do |example|
  helper.freeze_time do
    example.run
  end
end

around do |example|
  travel(1.day, &example)
end

around do |example|
  freeze_time do
    example&.run
  end
end

around(:each, :foo) do |example|
  freeze_time do
    example.run
  end
end

around do |example|
  freeze_time(&:run)
end

before { travel_to(time) }
