it 'captures output' do
  expect { my_app.print_report }.to output('Hello').to_stdout
end

before(:all) do
  $stdout = StringIO.new
end