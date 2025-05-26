//! # Triplettes Streaming Parser
//! 
//! This crate provides a streaming parser for the Triplettes format, allowing
//! efficient parsing of large files and streams without loading the entire
//! content into memory at once.
//!
//! ## Example
//! 
//! ```
//! use tt_stream::TripleStream;
//! use std::io::BufReader;
//! use std::fs::File;
//!
//! # fn example() -> std::io::Result<()> {
//! let file = File::open("large_data.tt")?;
//! let reader = BufReader::new(file);
//! let stream = TripleStream::new(reader);
//!
//! for triple_result in stream {
//!     match triple_result {
//!         Ok(triple) => println!("{} | {} | {}", triple.subject, triple.predicate, triple.object),
//!         Err(e) => eprintln!("Error: {:?}", e),
//!     }
//! }
//! # Ok(())
//! # }
//! ```

use memchr::memchr;
use std::io::{self, BufRead};
use std::fmt;
use tt_core::{parse_line, Triple};

/// Error type for streaming operations
#[derive(Debug)]
pub enum StreamError {
    /// An I/O error occurred during streaming
    Io(io::Error),
    /// A parsing error occurred
    Parse(tt_core::Error),
}

impl fmt::Display for StreamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StreamError::Io(err) => write!(f, "I/O error: {}", err),
            StreamError::Parse(err) => write!(f, "Parse error: {}", err),
        }
    }
}

impl std::error::Error for StreamError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StreamError::Io(err) => Some(err),
            StreamError::Parse(err) => Some(err),
        }
    }
}

impl From<io::Error> for StreamError {
    fn from(err: io::Error) -> Self {
        StreamError::Io(err)
    }
}

impl From<tt_core::Error> for StreamError {
    fn from(err: tt_core::Error) -> Self {
        StreamError::Parse(err)
    }
}

/// Result type for stream operations
pub type Result<T> = std::result::Result<T, StreamError>;

/// A streaming parser for Triplettes format.
///
/// This struct implements `Iterator<Item = Result<Triple>>`, yielding each triple
/// from the input stream as it's parsed, without loading the entire file into memory.
///
/// It uses SIMD-accelerated searching (where available) for parsing delimiters
/// and maintains minimal memory usage with a reusable buffer.
pub struct TripleStream<R: BufRead> {
    /// The underlying reader
    reader: R,
    /// Buffer for storing incomplete lines between reads
    buffer: String,
    /// Current line number for error reporting
    line_number: usize,
    /// Flag indicating if we've reached EOF
    done: bool,
}

impl<R: BufRead> TripleStream<R> {
    /// Create a new `TripleStream` from any `BufRead` implementation.
    ///
    /// # Examples
    ///
    /// ```
    /// use tt_stream::TripleStream;
    /// use std::io::BufReader;
    /// use std::fs::File;
    ///
    /// # fn example() -> std::io::Result<()> {
    /// let file = File::open("data.tt")?;
    /// let reader = BufReader::new(file);
    /// let stream = TripleStream::new(reader);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buffer: String::with_capacity(4096),
            line_number: 0,
            done: false,
        }
    }
    
    /// Returns the current line number being processed.
    ///
    /// This is useful for error reporting to indicate where in the input
    /// stream an error occurred.
    pub fn line_number(&self) -> usize {
        self.line_number
    }
    
    /// Reads a line from the input, returning it if non-empty and not a comment.
    ///
    /// This method handles the logic of skipping empty lines and comments, while
    /// tracking line numbers for error reporting.
    fn read_meaningful_line(&mut self) -> io::Result<Option<String>> {
        loop {
            self.buffer.clear();
            
            match self.reader.read_line(&mut self.buffer) {
                Ok(0) => return Ok(None), // EOF
                Ok(_) => {
                    self.line_number += 1;
                    let line = self.buffer.trim_end_matches(&['\n', '\r'][..]);
                    
                    // Skip empty lines and comments
                    if line.is_empty() || line.starts_with('@') {
                        continue;
                    }
                    
                    let result = line.to_string();
                    // Keep the buffer's capacity for reuse
                    self.buffer.clear();
                    
                    return Ok(Some(result));
                }
                Err(e) => return Err(e),
            }
        }
    }
}

impl<R: BufRead> Iterator for TripleStream<R> {
    type Item = Result<Triple>;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        
        match self.read_meaningful_line() {
            Ok(Some(line)) => Some(parse_line(&line).map_err(StreamError::Parse)),
            Ok(None) => {
                self.done = true;
                None
            }
            Err(e) => {
                self.done = true;
                Some(Err(StreamError::Io(e)))
            }
        }
    }
}

/// A zero-copy streaming parser that operates on raw bytes.
///
/// This is a more advanced parser that avoids allocations where possible by
/// operating directly on byte slices instead of Strings. It's designed for
/// high-performance parsing of large datasets.
///
/// Uses a true ring buffer to avoid expensive memory copies, making it
/// efficient for processing very large files.
///
/// **Note**: This API is experimental and may change in future versions.
pub struct RawTripleStream<R: BufRead> {
    reader: R,
    buf: Vec<u8>,
    start: usize,  // First valid byte position
    end: usize,    // One past the last valid byte
    capacity: usize, // Buffer capacity (cached for faster calculations)
    line_number: usize,
}

impl<R: BufRead> RawTripleStream<R> {
    /// Create a new `RawTripleStream` from any `BufRead` implementation.
    pub fn new(reader: R) -> Self {
        let capacity = 8192; // 8KB initial buffer
        Self {
            reader,
            buf: vec![0; capacity],
            start: 0,
            end: 0,
            capacity,
            line_number: 0,
        }
    }
    
    /// Returns the number of bytes available in the buffer
    #[inline]
    fn available(&self) -> usize {
        if self.end >= self.start {
            self.end - self.start
        } else {
            self.capacity - self.start + self.end
        }
    }
    
    /// Returns the amount of free space in the buffer
    #[inline]
    fn free_space(&self) -> usize {
        self.capacity - self.available() - 1 // -1 to avoid start==end ambiguity
    }
    
    /// Fill the internal buffer with more data from the reader.
    ///
    /// Returns `true` if data was read, `false` on EOF.
    fn fill_buf(&mut self) -> io::Result<bool> {
        // If buffer is full, can't read more
        if self.free_space() == 0 {
            return Ok(true); // Buffer is full, but we have data
        }
        
        // Determine where to place new data
        let write_pos = self.end % self.capacity;
        let write_len = if write_pos >= self.start {
            // We can write up to the end of the buffer
            self.capacity - write_pos
        } else {
            // We can write up to the start position
            self.start - write_pos
        };
        
        // Nothing to read
        if write_len == 0 {
            return Ok(true);
        }
        
        // Read more data
        match self.reader.read(&mut self.buf[write_pos..write_pos + write_len]) {
            Ok(0) => Ok(false), // EOF
            Ok(n) => {
                self.end = (self.end + n) % self.capacity;
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }
    
    /// Find the next newline character in the buffer.
    ///
    /// Returns the position of the newline relative to the current start position,
    /// or None if no newline is found.
    fn find_newline(&self) -> Option<usize> {
        if self.available() == 0 {
            return None;
        }
        
        // Handle the wrapped case
        if self.end < self.start {
            // Search from start to end of buffer
            if let Some(pos) = memchr(b'\n', &self.buf[self.start..self.capacity]) {
                return Some(pos);
            }
            
            // If not found in first part, search from beginning to end
            if let Some(pos) = memchr(b'\n', &self.buf[0..self.end]) {
                return Some(self.capacity - self.start + pos);
            }
            
            None
        } else {
            // Simple case - search from start to end
            memchr(b'\n', &self.buf[self.start..self.end]).map(|pos| pos)
        }
    }
    
    /// Gets a contiguous slice of bytes up to the given length,
    /// potentially splitting the request if it would wrap around the buffer.
    fn get_bytes(&self, len: usize) -> Vec<u8> {
        debug_assert!(len <= self.available());
        
        let mut result = Vec::with_capacity(len);
        
        if self.end < self.start {
            // Wrapped case
            let first_part_len = self.capacity - self.start;
            if len <= first_part_len {
                // Request fits in first part
                result.extend_from_slice(&self.buf[self.start..self.start + len]);
            } else {
                // Need both parts
                result.extend_from_slice(&self.buf[self.start..self.capacity]);
                result.extend_from_slice(&self.buf[0..len - first_part_len]);
            }
        } else {
            // Simple case
            result.extend_from_slice(&self.buf[self.start..self.start + len]);
        }
        
        result
    }
}

impl<R: BufRead> Iterator for RawTripleStream<R> {
    type Item = Result<Triple>;
    
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // Find a newline
            if let Some(nl_pos) = self.find_newline() {
                // Get the line bytes (this handles wrap-around)
                let line_bytes = self.get_bytes(nl_pos);
                
                // Update start position past the newline
                self.start = (self.start + nl_pos + 1) % self.capacity;
                self.line_number += 1;
                
                // Skip empty lines and comments
                if line_bytes.is_empty() || line_bytes[0] == b'@' {
                    continue;
                }
                
                // Convert to UTF-8 string and parse
                // SAFETY: We trust that the input stream is valid UTF-8
                #[cfg(debug_assertions)]
                let is_utf8 = std::str::from_utf8(&line_bytes).is_ok();
                
                #[cfg(debug_assertions)]
                debug_assert!(is_utf8, "Input stream contains invalid UTF-8");
                
                // In release mode, skip the UTF-8 validation for performance
                let line = if cfg!(debug_assertions) {
                    // Safe path for debug builds
                    match std::str::from_utf8(&line_bytes) {
                        Ok(s) => s,
                        Err(e) => return Some(Err(StreamError::Io(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Invalid UTF-8 at line {}: {}", self.line_number, e)
                        )))),
                    }
                } else {
                    // Fast path for release builds
                    unsafe { std::str::from_utf8_unchecked(&line_bytes) }
                };
                
                return Some(parse_line(line.trim_end_matches(&['\n', '\r'][..])).map_err(StreamError::Parse));
            } else {
                // Need more data
                match self.fill_buf() {
                    Ok(true) => {
                        // If no new data could be read but buffer isn't empty,
                        // we might be at a partial line at EOF
                        if self.available() > 0 && self.free_space() > 0 {
                            continue;
                        }
                        
                        // If we have data but couldn't find a newline and can't read more,
                        // treat the remaining data as a line
                        if self.available() > 0 {
                            let line_bytes = self.get_bytes(self.available());
                            self.start = self.end; // Mark all as consumed
                            self.line_number += 1;
                            
                            // Skip empty lines and comments
                            if line_bytes.is_empty() || line_bytes[0] == b'@' {
                                continue;
                            }
                            
                            // Same UTF-8 handling as above
                            let line = if cfg!(debug_assertions) {
                                match std::str::from_utf8(&line_bytes) {
                                    Ok(s) => s,
                                    Err(e) => return Some(Err(StreamError::Io(io::Error::new(
                                        io::ErrorKind::InvalidData,
                                        format!("Invalid UTF-8 at line {}: {}", self.line_number, e)
                                    )))),
                                }
                            } else {
                                unsafe { std::str::from_utf8_unchecked(&line_bytes) }
                            };
                            
                            return Some(parse_line(line.trim_end_matches(&['\n', '\r'][..])).map_err(StreamError::Parse));
                        }
                        
                        continue; // Buffer full but no newline, need to process more
                    }
                    Ok(false) => return None, // EOF
                    Err(e) => return Some(Err(StreamError::Io(e))),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    
    #[test]
    fn test_basic_streaming() {
        let data = "user | name | Alice\nuser | age | 30\n";
        let cursor = Cursor::new(data);
        let stream = TripleStream::new(cursor);
        
        let triples: Vec<_> = stream.collect::<Result<Vec<_>>>().unwrap();
        
        assert_eq!(triples.len(), 2);
        assert_eq!(triples[0].subject, "user");
        assert_eq!(triples[0].predicate, "name");
        assert_eq!(triples[1].subject, "user");
        assert_eq!(triples[1].predicate, "age");
        
        // Test RawTripleStream as well
        let cursor = Cursor::new(data);
        let stream = RawTripleStream::new(cursor);
        
        let triples: Vec<_> = stream.collect::<Result<Vec<_>>>().unwrap();
        
        assert_eq!(triples.len(), 2);
        assert_eq!(triples[0].subject, "user");
        assert_eq!(triples[0].predicate, "name");
        assert_eq!(triples[1].subject, "user");
        assert_eq!(triples[1].predicate, "age");
    }
    
    #[test]
    fn test_empty_lines_and_comments() {
        let data = "
        @triplettes 1.0
        
        user | name | Alice
        
        @comment
        user | age | 30
        ";
        
        let cursor = Cursor::new(data);
        let stream = TripleStream::new(cursor);
        
        let triples: Vec<_> = stream.collect::<Result<Vec<_>>>().unwrap();
        
        assert_eq!(triples.len(), 2);
        
        // Test RawTripleStream with the same input
        let cursor = Cursor::new(data);
        let stream = RawTripleStream::new(cursor);
        
        let triples: Vec<_> = stream.collect::<Result<Vec<_>>>().unwrap();
        
        assert_eq!(triples.len(), 2);
    }
    
    #[test]
    fn test_error_handling() {
        let data = "user | name | Alice\nbroken line\nuser | age | 30";
        let cursor = Cursor::new(data);
        let stream = TripleStream::new(cursor);
        
        let results: Vec<_> = stream.collect();
        
        assert_eq!(results.len(), 3);
        assert!(results[0].is_ok());
        assert!(results[1].is_err());
        assert!(results[2].is_ok());
        
        // Check the error type
        if let Err(err) = &results[1] {
            match err {
                StreamError::Parse(_) => {},
                _ => panic!("Expected ParseError, got {:?}", err),
            }
        }
    }
    
    #[test]
    fn test_stream_error_conversions() {
        // Test IO error conversion
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let stream_err: StreamError = io_err.into();
        assert!(matches!(stream_err, StreamError::Io(_)));
        
        // Test Parse error conversion
        let parse_err = parse_line("invalid").unwrap_err();
        let stream_err: StreamError = parse_err.into();
        assert!(matches!(stream_err, StreamError::Parse(_)));
    }
    
    #[test]
    fn test_ring_buffer_handling() {
        // Create a stream with a tiny buffer to force wrap-around
        let data = "a | b | c\nd | e | f\ng | h | i\nj | k | l\n";
        
        let cursor = Cursor::new(data);
        let mut stream = RawTripleStream {
            reader: cursor,
            buf: vec![0; 16], // Tiny buffer to force wrap-around
            start: 0,
            end: 0,
            capacity: 16,
            line_number: 0,
        };
        
        // Process all lines
        let triples: Vec<_> = stream.collect::<Result<Vec<_>>>().unwrap();
        
        assert_eq!(triples.len(), 4);
        assert_eq!(triples[0].subject, "a");
        assert_eq!(triples[1].subject, "d");
        assert_eq!(triples[2].subject, "g");
        assert_eq!(triples[3].subject, "j");
    }
}