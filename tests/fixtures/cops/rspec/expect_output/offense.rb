it 'captures output' do
  $stdout = StringIO.new
  ^^^^^^^ RSpec/ExpectOutput: Use `expect { ... }.to output(...).to_stdout` instead of mutating $stdout.
end