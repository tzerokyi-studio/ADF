package github

import (
    "encoding/json"
    "os"
    "testing"
)

func TestADFSourceWireExport(t *testing.T) {
    page := json.RawMessage(`{"items":[{"id":1,"node_id":"A","content_type":"issue"}],"pageInfo":{"hasNextPage":true,"hasPreviousPage":false,"nextCursor":"next"}}`)
    batch := json.RawMessage(`{"total":3,"succeeded":1,"failed":1,"unknown":1,"results":[{"index":0,"status":"succeeded","ref":{"node_id":"A"},"item":{"node_id":"A"}},{"index":1,"status":"failed","ref":{"node_id":"B"},"error":{"code":"invalid_item_ref","message":"missing"}},{"index":2,"status":"unknown","ref":{"node_id":"C"},"error":{"code":"mutation_unconfirmed","message":"transport"}}]}`)
    typedPage, err := decodeProjectsListOutput("list_project_items", page)
    if err != nil { t.Fatal(err) }
    typedBatch, err := decodeProjectsWriteOutput("update_project_items", batch)
    if err != nil { t.Fatal(err) }
    result, err := json.Marshal(map[string]any{"legacy_page":page,"typed_page":typedPage,
        "legacy_batch":batch,"typed_batch":typedBatch})
    if err != nil { t.Fatal(err) }
    if err=os.WriteFile(os.Getenv("ADF_PROJECT_WIRE_OUT"),result,0600);err!=nil { t.Fatal(err) }
}
