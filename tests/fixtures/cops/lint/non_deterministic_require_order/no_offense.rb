Dir['./lib/**/*.rb'].sort.each do |file|
  require file
end
Dir.glob('./x/*.rb').sort.each { |f| require f }
Dir.glob('./x/*.rb').sort.each(&method(:require))
Dir['x'].sort.each { |f| require f }
Dir['x'].each { |f| puts f }
Dir['x'].map { |f| require f }
files.each { |f| require f }
Dir['x'].each { |f| require File.basename(f) }
Dir['x'].each { |f| require_relative f + '.rb' }
require 'x'
Dir['x'].each_with_index { |f, i| require f }
loop { require 'x' }
