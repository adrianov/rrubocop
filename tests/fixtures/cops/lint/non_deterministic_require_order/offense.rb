Dir['./lib/**/*.rb'].each do |file|
^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/NonDeterministicRequireOrder: Sort files before requiring them.
  require file
end
Dir.glob('./x/*.rb') { |f| require f }
^^^^^^^^^^^^^^^^^^^^ Lint/NonDeterministicRequireOrder: Sort files before requiring them.
Dir.glob('./x/*.rb', &method(:require))
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/NonDeterministicRequireOrder: Sort files before requiring them.
Dir['x'].each(&method(:require))
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/NonDeterministicRequireOrder: Sort files before requiring them.
Dir['x'].each { require _1 }
^^^^^^^^^^^^^ Lint/NonDeterministicRequireOrder: Sort files before requiring them.
