use std::sync::Arc;

pub struct Binding<T>
{
    read: Arc<dyn Fn() -> T>,
}

impl<T> Binding<T>
{
    pub fn new(read: impl Fn() -> T + 'static) -> Self
    {
        Self {
            read: Arc::new(read),
        }
    }

    pub fn get(&self) -> T
    {
        (self.read)()
    }
}

impl<T> Clone for Binding<T>
{
    fn clone(&self) -> Self
    {
        Self {
            read: Arc::clone(&self.read),
        }
    }
}

impl<T: Clone + 'static> Binding<T>
{
    pub fn value(value: T) -> Self
    {
        let value = Arc::new(value);
        Self::new(move || (*value).clone())
    }
}

pub struct CachedBinding<T>
{
    binding: Binding<T>,
    value: T,
}

impl<T: Clone + PartialEq + 'static> CachedBinding<T>
{
    pub fn new(binding: Binding<T>) -> Self
    {
        let value = binding.get();
        Self { binding, value }
    }

    pub fn value(value: T) -> Self
    {
        Self::new(Binding::value(value))
    }

    pub fn get(&self) -> &T
    {
        &self.value
    }

    pub fn poll(&mut self) -> bool
    {
        let next = self.binding.get();
        if next != self.value
        {
            self.value = next;
            true
        }
        else
        {
            false
        }
    }

    pub fn set(&mut self, binding: Binding<T>)
    {
        self.binding = binding;
        self.poll();
    }

    pub fn binding(&self) -> &Binding<T>
    {
        &self.binding
    }
}

#[cfg(test)]
mod tests
{
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn poll_detects_change()
    {
        let source = Rc::new(Cell::new(1.0f32));
        let read = {
            let source = source.clone();
            move || source.get()
        };
        let mut cached = CachedBinding::new(Binding::new(read));
        assert!(!cached.poll());
        source.set(2.0);
        assert!(cached.poll());
        assert_eq!(*cached.get(), 2.0);
    }

    #[test]
    fn static_value_binding_never_changes()
    {
        let mut cached = CachedBinding::value(7u32);
        assert!(!cached.poll());
        assert_eq!(*cached.get(), 7);
    }
}