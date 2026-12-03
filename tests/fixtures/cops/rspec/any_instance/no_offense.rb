let(:my_instance) { instance_double(MyClass) }
before { allow(my_instance).to receive(:foo) }