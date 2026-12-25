File.expand_path(__dir__)
File.expand_path(__FILE__)
File.expand_path('..', __dir__)
Pathname(__dir__).parent.expand_path
Pathname.new(__dir__).parent.expand_path
file.expand_path('..', __FILE__)
File.expand_path('../..')
