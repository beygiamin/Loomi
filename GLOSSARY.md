# Local Movie Library

This context describes films and the local media files Loomi indexes for them.

## Language

**Movie**:
A film as a work or title, distinct from any local copy. A Movie has a stable Loomi identity independent of metadata providers, is created only when its film identity is known, and may be associated with multiple MovieFiles.

**MediaFile**:
One location-specific local media-file record indexed by Loomi, with path-specific file facts and availability independent of any film or episode identity. A MediaFile may be associated with a Movie or a TV Episode.

**MovieFile**:
The movie-library use of a MediaFile. A MovieFile may be linked to at most one Movie or remain unmatched; a changed path is a new entry unless explicitly relocated.

**Availability**:
Whether Loomi can currently confirm that a MediaFile is available, missing after its parent location was checked, or unknown because its status could not be determined. Last observed file facts remain useful even when current availability is not confirmed.

**TV Show**:
A television work that contains seasons.

**Season**:
One numbered collection of episodes belonging to a TV Show. A TV Show has many Seasons.

**Episode**:
One numbered episode belonging to a Season. A Season has many Episodes.
