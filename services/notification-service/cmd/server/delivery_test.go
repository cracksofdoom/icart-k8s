package main

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestEgoSMSRequestAndResponse(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.Header.Get("Content-Type") != "application/json" {
			t.Errorf("unexpected request headers")
		}
		var payload struct {
			Method   string `json:"method"`
			UserData struct {
				Username string `json:"username"`
				Password string `json:"password"`
			} `json:"userdata"`
			MsgData []struct {
				Number   string `json:"number"`
				Message  string `json:"message"`
				SenderID string `json:"senderid"`
				Priority string `json:"priority"`
			} `json:"msgdata"`
		}
		if err := json.NewDecoder(r.Body).Decode(&payload); err != nil {
			t.Errorf("decode: %v", err)
		}
		if payload.Method != "SendSms" || payload.UserData.Username != "user" || payload.UserData.Password != "pass" || len(payload.MsgData) != 1 || payload.MsgData[0].Number != "256781230949" || payload.MsgData[0].SenderID != "ICART" || payload.MsgData[0].Priority != "1" {
			t.Errorf("unexpected EgoSMS payload: %+v", payload)
		}
		_, _ = w.Write([]byte(`{"Status":"OK","Message":"sent"}`))
	}))
	defer server.Close()
	s := sender{smsURL: server.URL, smsUser: "user", smsPassword: "pass", smsSender: "ICART", http: server.Client()}
	if err := s.sms(context.Background(), "+256781230949", "Order confirmed"); err != nil {
		t.Fatal(err)
	}
}

func TestEgoSMSRejectsNonOK(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, _ *http.Request) {
		_, _ = w.Write([]byte(`{"Status":"Failed","Message":"bad sender"}`))
	}))
	defer server.Close()
	s := sender{smsURL: server.URL, smsUser: "user", smsPassword: "pass", smsSender: "ICART", http: server.Client()}
	if err := s.sms(context.Background(), "0781230949", "Order confirmed"); err == nil {
		t.Fatal("expected provider rejection")
	}
}
