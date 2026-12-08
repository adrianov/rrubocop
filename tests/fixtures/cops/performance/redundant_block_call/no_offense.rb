def method(&block)
  yield
end

def method
  block.call
end

def method(&block)
end

obj.call

def reassigned(&block)
  block = proc { 1 }
  block.call
end

def passes_block(&block)
  block.call(&other)
  block.call
end

def forwards(&block)
  other(&block)
end

def shadowed(&block)
  items.each { |block| block.call }
end

def literal_block(&block)
  block.call { |x| x }
end

def other_receiver(&block)
  proc.call
  other.call
end

def safe(&block)
  block&.call(payload)
end
