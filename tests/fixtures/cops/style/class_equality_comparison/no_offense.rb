var == Date
var.instance_of?(Date)
var.class === Date
def ==(other)
  self.class == other.class
end
def equal?(other)
  var.class.equal?(other.class)
end
def eql?(other)
  var.class.eql?(other.class)
end
