Time.use_zone('EST') do
  Time.now
end
time.zone = 'EST'
DateTime.zone = 'UTC'
Foo::Time.zone = 'EST'
