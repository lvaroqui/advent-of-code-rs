pub enum MaybeShared<T> {
    Shared(T),
    Separate(T, T),
}
